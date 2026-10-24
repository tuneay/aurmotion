//! The runtime's coded rejections. Every way a module can fail is one of these; the engine
//! never crashes on a module.

use std::fmt;

/// Why a module was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum CodeCode {
    /// The module's bytes are missing or do not match the contract's hash: changed code is a
    /// new primitive version (ADR 0028).
    ModuleHash,
    /// The JavaScript does not parse.
    Syntax,
    /// The module imports another: the module system is closed, no file and no network.
    Import,
    /// The entry point is not an exported function.
    Entry,
    /// The module reached for the clock (`Date`, `performance`, timers).
    Clock,
    /// The module reached for files or the host (`require`, `process`…).
    File,
    /// The module reached for the network (`fetch`, `WebSocket`…).
    Network,
    /// `Math.random` in a primitive whose contract declares no seed.
    Random,
    /// The module left asynchronous work behind (a promise job, a dynamic import).
    Async,
    /// The module ran past its fuel budget.
    TimeLimit,
    /// The module ran past its memory limit.
    MemoryLimit,
    /// The module ran past its stack limit.
    StackLimit,
    /// The module threw.
    Exception,
    /// The output is not the logic API's shape, or a value is not finite.
    BadOutput,
    /// The output names a property the contract does not declare.
    UndeclaredProperty,
    /// A value is outside its channel's range.
    OutputRange,
    /// A channel without an evaluation meaning yet.
    UnsupportedChannel,
    /// A WGSL module does not validate, or lacks its entry point.
    Shader,
}

impl CodeCode {
    /// The code as reports write it.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            CodeCode::ModuleHash => "module_hash",
            CodeCode::Syntax => "syntax",
            CodeCode::Import => "import",
            CodeCode::Entry => "entry",
            CodeCode::Clock => "clock",
            CodeCode::File => "file",
            CodeCode::Network => "network",
            CodeCode::Random => "random",
            CodeCode::Async => "async",
            CodeCode::TimeLimit => "time_limit",
            CodeCode::MemoryLimit => "memory_limit",
            CodeCode::StackLimit => "stack_limit",
            CodeCode::Exception => "exception",
            CodeCode::BadOutput => "bad_output",
            CodeCode::UndeclaredProperty => "undeclared_property",
            CodeCode::OutputRange => "output_range",
            CodeCode::UnsupportedChannel => "unsupported_channel",
            CodeCode::Shader => "shader",
        }
    }
}

/// A coded rejection.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CodeError {
    /// What went wrong.
    pub code: CodeCode,
    /// For people.
    pub message: String,
}

impl CodeError {
    pub(crate) fn new(code: CodeCode, message: impl Into<String>) -> CodeError {
        CodeError {
            code,
            message: message.into(),
        }
    }
}

impl fmt::Display for CodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.code.as_str(), self.message)
    }
}

impl std::error::Error for CodeError {}
