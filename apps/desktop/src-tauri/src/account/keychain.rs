//! The refresh token in the macOS keychain (ADR 0079): one generic password item, by service
//! and account, in the login keychain. Only the refresh token goes there; the access token
//! lives in memory and dies with the process. Signing out deletes the item.
//!
//! Security.framework's item functions take `CFDictionary`s; `NSDictionary` is toll-free
//! bridged to it, and its `CFString` keys are `NSString`s, so the dictionaries are built with
//! Foundation and passed as they are.

use std::ffi::c_void;

use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2_foundation::{NSData, NSMutableDictionary, NSNumber, NSString};

use super::Vault;

type OsStatus = i32;
const ERR_SEC_SUCCESS: OsStatus = 0;
const ERR_SEC_ITEM_NOT_FOUND: OsStatus = -25300;
const ERR_SEC_DUPLICATE_ITEM: OsStatus = -25299;

#[link(name = "Security", kind = "framework")]
unsafe extern "C" {
    static kSecClass: *const NSString;
    static kSecClassGenericPassword: *const NSString;
    static kSecAttrService: *const NSString;
    static kSecAttrAccount: *const NSString;
    static kSecAttrLabel: *const NSString;
    static kSecValueData: *const NSString;
    static kSecReturnData: *const NSString;
    static kSecMatchLimit: *const NSString;
    static kSecMatchLimitOne: *const NSString;
    fn SecItemAdd(attributes: *const c_void, result: *mut *const c_void) -> OsStatus;
    fn SecItemCopyMatching(query: *const c_void, result: *mut *const c_void) -> OsStatus;
    fn SecItemUpdate(query: *const c_void, attributes: *const c_void) -> OsStatus;
    fn SecItemDelete(query: *const c_void) -> OsStatus;
}

/// The keychain item that holds the refresh token.
pub struct Keychain {
    service: String,
    account: String,
}

impl Keychain {
    /// The item of `service` (the app's identifier) and `account`.
    #[must_use]
    pub fn new(service: &str, account: &str) -> Keychain {
        Keychain {
            service: service.to_owned(),
            account: account.to_owned(),
        }
    }

    /// The query that names the item.
    fn query(&self) -> Retained<NSMutableDictionary<NSString, AnyObject>> {
        let query = NSMutableDictionary::<NSString, AnyObject>::new();
        // SAFETY: the constants are Security.framework's `CFStringRef`s, alive for the process;
        // `CFString` is toll-free bridged to `NSString`.
        unsafe {
            put(&query, kSecClass, &*kSecClassGenericPassword);
            put(&query, kSecAttrService, &NSString::from_str(&self.service));
            put(&query, kSecAttrAccount, &NSString::from_str(&self.account));
        }
        query
    }
}

/// Sets `key` to `value` in `dict`.
///
/// # Safety
///
/// `key` points to a live `NSString`.
unsafe fn put(
    dict: &NSMutableDictionary<NSString, AnyObject>,
    key: *const NSString,
    value: &AnyObject,
) {
    // SAFETY: the caller promises `key` is a live string; the dictionary copies its keys.
    unsafe {
        dict.setObject_forKey(value, objc2::runtime::ProtocolObject::from_ref(&*key));
    }
}

/// The dictionary as the `CFDictionaryRef` Security.framework takes.
fn cf(dict: &NSMutableDictionary<NSString, AnyObject>) -> *const c_void {
    std::ptr::from_ref(dict).cast()
}

impl Vault for Keychain {
    fn load(&self) -> Result<Option<String>, String> {
        let query = self.query();
        let mut result: *const c_void = std::ptr::null();
        // SAFETY: the constants are live `CFStringRef`s; the query is a live dictionary; on
        // success `result` is a +1 `CFData`, which `Retained::from_raw` takes over.
        let status = unsafe {
            put(&query, kSecReturnData, &NSNumber::new_bool(true));
            put(&query, kSecMatchLimit, &*kSecMatchLimitOne);
            SecItemCopyMatching(cf(&query), &raw mut result)
        };
        match status {
            ERR_SEC_SUCCESS => {
                // SAFETY: see above; a generic password's data is a `CFData`.
                let data = unsafe { Retained::from_raw(result.cast::<NSData>().cast_mut()) }
                    .ok_or_else(|| "anahtar zinciri boş veri döndü".to_owned())?;
                String::from_utf8(data.to_vec())
                    .map(Some)
                    .map_err(|_| "anahtar zincirindeki kayıt okunamadı".to_owned())
            }
            ERR_SEC_ITEM_NOT_FOUND => Ok(None),
            other => Err(format!("anahtar zinciri okunamadı ({other})")),
        }
    }

    fn store(&self, secret: &str) -> Result<(), String> {
        let data = NSData::with_bytes(secret.as_bytes());
        let attributes = self.query();
        // SAFETY: live constants and dictionaries; no result is asked for.
        let status = unsafe {
            put(&attributes, kSecValueData, &data);
            put(&attributes, kSecAttrLabel, &NSString::from_str("aurmotion"));
            SecItemAdd(cf(&attributes), std::ptr::null_mut())
        };
        let status = if status == ERR_SEC_DUPLICATE_ITEM {
            let change = NSMutableDictionary::<NSString, AnyObject>::new();
            // SAFETY: as above.
            unsafe {
                put(&change, kSecValueData, &data);
                SecItemUpdate(cf(&self.query()), cf(&change))
            }
        } else {
            status
        };
        match status {
            ERR_SEC_SUCCESS => Ok(()),
            other => Err(format!("anahtar zincirine yazılamadı ({other})")),
        }
    }

    fn clear(&self) -> Result<(), String> {
        // SAFETY: a live query dictionary.
        let status = unsafe { SecItemDelete(cf(&self.query())) };
        match status {
            ERR_SEC_SUCCESS | ERR_SEC_ITEM_NOT_FOUND => Ok(()),
            other => Err(format!("anahtar zinciri temizlenemedi ({other})")),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_item_is_written_read_replaced_and_cleared() {
        // A service of its own, so the test never touches the app's item.
        let service = format!("com.aurmotion.desktop.test.{}", std::process::id());
        let keychain = Keychain::new(&service, "refresh-token");
        keychain.clear().unwrap();
        assert_eq!(keychain.load().unwrap(), None);
        keychain.store("first").unwrap();
        assert_eq!(keychain.load().unwrap().as_deref(), Some("first"));
        keychain.store("second").unwrap();
        assert_eq!(keychain.load().unwrap().as_deref(), Some("second"));
        keychain.clear().unwrap();
        assert_eq!(keychain.load().unwrap(), None);
        keychain.clear().unwrap();
    }
}
