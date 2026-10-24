//! The bridge between the shell and the panels (ADR 0067): Rust owns the document; the panels
//! subscribe to the [`Projection`] the shell emits as the `projection` event whenever it
//! changes, learn the window's visible size from the [`Layout`] event (ADR 0019, rule 2), and
//! act only through [`Command`]. These types are the single source of the TypeScript in
//! `packages/types/src/desktop.ts` (ADR 0016): `atelier-desktop-schema` writes their JSON
//! Schema, `scripts/check.sh types` generates and checks the TypeScript.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use atelier_doc::{Document, Fps, Node, PropValue, StateHash};
use atelier_render::RenderRecord;
use atelier_solver::Solution;
use schemars::JsonSchema;
use schemars::generate::SchemaSettings;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::time::{span, timecode};

/// The event that carries a [`Projection`].
pub const PROJECTION_EVENT: &str = "projection";
/// The event that carries a [`Layout`].
pub const LAYOUT_EVENT: &str = "layout";
/// The command the panels invoke with a [`Command`].
pub const COMMAND: &str = "command";

/// Everything the panels see. Emitted whole; the panels keep no copy of the document.
#[derive(Clone, Debug, Default, PartialEq, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Projection {
    /// The open document, if any.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub document: Option<DocumentView>,
    /// The playhead and whether the film plays.
    pub playback: PlaybackView,
    /// The frame on the canvas, with its proof.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shown: Option<ShownFrame>,
    /// Scenes whose frames are being rendered: how many are cached of how many.
    pub cached: CacheView,
    /// What last went wrong, for the status bar; cleared by the next command that succeeds.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

/// The frame cache, for the status bar.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CacheView {
    /// Frames rendered and kept.
    pub frames: usize,
    /// Bytes they take.
    pub bytes: usize,
}

/// The open document as the panels show it.
#[derive(Clone, Debug, PartialEq, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DocumentView {
    /// The file's path.
    pub path: String,
    /// The file's name, for the title bar.
    pub name: String,
    /// The document's state hash (`spec/05` §1).
    pub state_hash: String,
    /// The film node.
    pub film: FilmView,
    /// The scenes in time order; a film without scenes is one row of its own.
    pub scenes: Vec<SceneView>,
    /// Every layer, in document order.
    pub layers: Vec<LayerView>,
    /// The asset slots and whether their files were supplied.
    pub assets: Vec<AssetView>,
}

/// The film node (`spec/02` §1.1) and its solved range.
#[derive(Clone, Debug, PartialEq, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FilmView {
    /// Canvas width in design pixels.
    pub width_px: i64,
    /// Canvas height in design pixels.
    pub height_px: i64,
    /// The master frame rate.
    pub fps: Fps,
    /// The first frame.
    pub first_frame: i64,
    /// One past the last frame.
    pub end_frame: i64,
    /// The whole length as a timecode.
    pub duration: String,
    /// `feature` or `brand`.
    pub genre: String,
    /// The narrative contract.
    pub narrative_contract: String,
    /// The film's language tag.
    pub language: String,
    /// The beat grid, if the film has one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tempo: Option<TempoView>,
}

/// The beat grid (`spec/02` §1.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TempoView {
    /// Thousandths of a BPM.
    pub bpm_milli: i64,
    /// The film time of a downbeat.
    pub origin_ms: i64,
    /// Beats in a bar.
    pub beats_per_bar: i64,
}

/// A scene row of the sidebar.
#[derive(Clone, Debug, PartialEq, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SceneView {
    /// The node id; `film` for a film without scenes.
    pub id: String,
    /// The first frame.
    pub first_frame: i64,
    /// One past the last frame.
    pub end_frame: i64,
    /// `"0:00 – 0:02"`.
    pub span: String,
    /// Why the shot exists.
    pub intent: String,
    /// The scene's first frame as the engine rendered it, a PNG data URL; absent until
    /// rendered.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thumbnail: Option<String>,
}

/// A layer and its document values, read only.
#[derive(Clone, Debug, PartialEq, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct LayerView {
    /// The node id.
    pub id: String,
    /// The primitive at its version.
    pub primitive: String,
    /// The parent node.
    pub parent: String,
    /// `read`, `texture` or `none`.
    pub text_role: String,
    /// The first frame the layer is on.
    pub first_frame: i64,
    /// One past its last frame.
    pub end_frame: i64,
    /// The primitive's parameters, as the document writes them.
    pub props: BTreeMap<String, PropValue>,
    /// The motion intents.
    pub motions: Vec<MotionView>,
}

/// A motion intent of a layer.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MotionView {
    /// The primitive's motion slot.
    pub slot: String,
    /// `enter`, `exit` or another role.
    pub role: String,
    /// The curve token.
    pub curve: String,
    /// Why.
    pub cause: String,
}

/// An asset slot and whether its file came with the document.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct AssetView {
    /// The slot id.
    pub id: String,
    /// `vector`, `font`, …
    pub kind: String,
    /// The content hash the document names, if any.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hash: Option<String>,
    /// Whether a file with that hash was supplied.
    pub supplied: bool,
    /// The slot's note.
    pub note: String,
}

/// The playhead.
#[derive(Clone, Debug, Default, PartialEq, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PlaybackView {
    /// Whether the film plays.
    pub playing: bool,
    /// The frame the playhead is on (its target while it springs).
    pub frame: i64,
    /// `"00:03:18"`.
    pub timecode: String,
    /// `"0:03,8"`.
    pub clock: String,
}

/// The frame on the canvas and the proof it is the engine's (FELSEFE, ilke 7).
#[derive(Clone, Debug, PartialEq, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ShownFrame {
    /// The frame number.
    pub frame: i64,
    /// `Frame::hash`, hex.
    pub hash: String,
    /// The render record of the frame.
    pub record: RecordView,
    /// How long the engine took to render it, in milliseconds.
    pub render_ms: f64,
}

/// The render record as the panels show it (`atelier_render::RenderRecord`).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RecordView {
    /// This engine.
    pub engine: String,
    /// The GPU API layer.
    pub wgpu: String,
    /// The vector rasterizer.
    pub vector: String,
    /// The shaper.
    pub text: String,
    /// The JavaScript engine of code-backed primitives.
    pub code: String,
    /// The GPU backend.
    pub backend: String,
    /// The adapter.
    pub adapter: String,
    /// The driver's version, or empty on Metal.
    pub driver_info: String,
    /// The OS release and build: Metal's driver.
    pub os_build: String,
    /// The compositor's working space.
    pub working_space: String,
    /// The still format.
    pub output: String,
    /// The fonts the frame sets text in.
    pub fonts: Vec<FontView>,
}

/// A font the frame uses.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FontView {
    /// The file's content hash.
    pub hash: String,
    /// The axis values.
    pub axes: String,
}

impl RecordView {
    /// The view of a record.
    #[must_use]
    pub fn of(record: &RenderRecord) -> RecordView {
        RecordView {
            engine: record.engine.clone(),
            wgpu: record.wgpu.clone(),
            vector: record.vector.clone(),
            text: record.text.clone(),
            code: record.code.clone(),
            backend: record.backend.clone(),
            adapter: record.adapter.clone(),
            driver_info: record.driver_info.clone(),
            os_build: record.os_build.clone(),
            working_space: record.working_space.clone(),
            output: record.output.clone(),
            fonts: record
                .fonts
                .iter()
                .map(|f| FontView {
                    hash: f.hash.clone(),
                    axes: f.axes.clone(),
                })
                .collect(),
        }
    }
}

/// What the panels ask of the shell, through the `command` invoke.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Command {
    /// The panel has mounted and listens: the shell sends the layout and the projection again.
    Ready,
    /// Open the native file dialog for a document and its asset files.
    OpenDialog,
    /// Open the document at `path` with the asset files at `assets`.
    Open {
        /// The document's path.
        path: String,
        /// The asset files; each is matched to the document's assets by its BLAKE3.
        assets: Vec<String>,
    },
    /// Open the native file dialog for asset files of the open document.
    AddAssetsDialog,
    /// Play from the playhead.
    Play,
    /// Pause at the playhead.
    Pause,
    /// Play or pause.
    TogglePlay,
    /// Go to `frame`, at once.
    GoTo {
        /// The frame.
        frame: i64,
    },
    /// Step by `frames` (negative steps back).
    Step {
        /// Frames to step.
        frames: i64,
    },
    /// Go to the first frame.
    Home,
    /// Go to the last frame.
    End,
    /// The panel's own measurement for the report: its first animation frame at a size.
    Report {
        /// What was measured.
        what: String,
        /// The panel's width in CSS pixels.
        width: f64,
        /// The panel's height in CSS pixels.
        height: f64,
    },
}

/// What the shell tells the panel about the window (ADR 0019, rule 2): the web view is as
/// tall as the screen and the window clips it, so the panel lays its status bar out at the
/// visible height itself.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Layout {
    /// The window's width in points.
    pub width: f64,
    /// The window's height in points: where the status bar's bottom edge is.
    pub visible_height: f64,
    /// The display's scale.
    pub scale: f64,
    /// The right edge of the window's standard buttons (close, minimize, zoom) in points, as the
    /// window reports it; the title bar's leading content starts after it.
    pub lights_width: f64,
}

/// The bridge's root, for the schema only: every type the panels and the shell share.
#[derive(JsonSchema)]
#[expect(dead_code, reason = "a schema only; the shell sends the parts")]
struct DesktopBridge {
    projection: Projection,
    command: Command,
    layout: Layout,
}

/// The schema bundle: `DesktopBridge` at the root, every type under `$defs`.
///
/// # Errors
///
/// Never for these types; the `Result` comes from turning the schema into JSON.
pub fn json_schema() -> Result<Value, serde_json::Error> {
    let generator = SchemaSettings::draft2020_12().into_generator();
    let schema = generator.into_root_schema_for::<DesktopBridge>();
    let mut value = serde_json::to_value(&schema)?;
    tidy(&mut value);
    Ok(value)
}

/// Two rewrites, as `atelier-doc` and `atelier-code` make for their schemas; neither changes
/// what is accepted:
/// - The projection has no null: an `Option` field is absent or present, so the `null` branch
///   schemars adds to it is dropped.
/// - A `$ref` with sibling keywords becomes `allOf: [$ref]`, because json-schema-to-typescript
///   inlines such a `$ref` and the TypeScript loses the type's name.
fn tidy(value: &mut Value) {
    match value {
        Value::Object(map) => {
            if let Some(Value::Array(types)) = map.get_mut("type") {
                types.retain(|t| t != "null");
                if types.len() == 1 {
                    let only = types.remove(0);
                    map.insert("type".into(), only);
                }
            }
            if let Some(Value::Array(any_of)) = map.get_mut("anyOf") {
                any_of.retain(|s| s.get("type").and_then(Value::as_str) != Some("null"));
                if any_of.len() == 1
                    && let Some(Value::Object(only)) = any_of.pop()
                {
                    map.remove("anyOf");
                    map.extend(only);
                }
            }
            if map.len() > 1
                && let Some(reference) = map.remove("$ref")
            {
                let only = serde_json::json!({ "$ref": reference });
                map.insert("allOf".into(), Value::Array(vec![only]));
            }
            map.values_mut().for_each(tidy);
        }
        Value::Array(items) => items.iter_mut().for_each(tidy),
        _ => {}
    }
}

/// A serde-renamed enum value as its string, `""` if it is not one.
fn name<T: Serialize>(v: &T) -> String {
    serde_json::to_value(v)
        .ok()
        .and_then(|v| v.as_str().map(str::to_owned))
        .unwrap_or_default()
}

impl DocumentView {
    /// The view of `doc` at `path`, solved as `solution`, with the asset hashes `supplied`.
    ///
    /// # Errors
    ///
    /// The document has no film, or its film anchors did not solve.
    pub fn of(
        doc: &Document,
        solution: &Solution,
        path: &Path,
        supplied: &BTreeSet<String>,
    ) -> Result<DocumentView, String> {
        let Some(Node::Film(film)) = doc.nodes.get("film") else {
            return Err("belgede film düğümü yok".into());
        };
        let fps = film.fps;
        let frame = |anchor: &str| {
            solution
                .frame(anchor, fps)
                .ok_or_else(|| format!("çözümde {anchor} çapası yok"))
        };
        let range = |id: &str| {
            Ok::<_, String>((frame(&format!("{id}.start"))?, frame(&format!("{id}.end"))?))
        };
        let (first, end) = (frame("film.start")?, frame("film.end")?);
        let canonical = atelier_doc::canonical_bytes(doc).map_err(|e| format!("{e:?}"))?;
        let mut scenes = Vec::new();
        let mut layers = Vec::new();
        for (id, node) in &doc.nodes {
            match node {
                Node::Scene(scene) => {
                    let (a, b) = range(id.as_str())?;
                    scenes.push(SceneView {
                        id: id.to_string(),
                        first_frame: a,
                        end_frame: b,
                        span: span(a, b, fps),
                        intent: scene.intent.to_string(),
                        thumbnail: None,
                    });
                }
                Node::Layer(layer) => {
                    let (a, b) = range(id.as_str())?;
                    layers.push(layer_view(id.as_str(), layer, a, b));
                }
                Node::Film(_) | Node::Group(_) => {}
            }
        }
        scenes.sort_by_key(|s| (s.first_frame, s.end_frame));
        if scenes.is_empty() {
            scenes.push(SceneView {
                id: "film".into(),
                first_frame: first,
                end_frame: end,
                span: span(first, end, fps),
                intent: film.narrative_contract.to_string(),
                thumbnail: None,
            });
        }
        Ok(DocumentView {
            path: path.display().to_string(),
            name: path
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default(),
            state_hash: StateHash::of(&canonical).to_string(),
            film: FilmView {
                width_px: film.canvas.width_px,
                height_px: film.canvas.height_px,
                fps,
                first_frame: first,
                end_frame: end,
                duration: timecode(end - first, fps),
                genre: name(&film.genre),
                narrative_contract: film.narrative_contract.to_string(),
                language: film.language.to_string(),
                tempo: film.tempo.map(|t| TempoView {
                    bpm_milli: t.bpm_milli,
                    origin_ms: t.origin_ms,
                    beats_per_bar: t.beats_per_bar,
                }),
            },
            scenes,
            layers,
            assets: asset_views(doc, supplied),
        })
    }
}

fn layer_view(id: &str, layer: &atelier_doc::Layer, first: i64, end: i64) -> LayerView {
    LayerView {
        id: id.to_owned(),
        primitive: layer.primitive.to_string(),
        parent: layer.parent.to_string(),
        text_role: name(&layer.text_role),
        first_frame: first,
        end_frame: end,
        props: layer
            .props
            .iter()
            .map(|(k, v)| (k.to_string(), v.clone()))
            .collect(),
        motions: layer
            .motions
            .iter()
            .map(|(slot, m)| MotionView {
                slot: slot.to_string(),
                role: name(&m.role),
                curve: m.curve.to_string(),
                cause: m.cause.to_string(),
            })
            .collect(),
    }
}

fn asset_views(doc: &Document, supplied: &BTreeSet<String>) -> Vec<AssetView> {
    doc.assets
        .iter()
        .map(|(id, asset)| AssetView {
            id: id.to_string(),
            kind: name(&asset.kind),
            hash: asset.hash.as_ref().map(ToString::to_string),
            supplied: asset
                .hash
                .as_ref()
                .is_some_and(|h| supplied.contains(h.as_str())),
            note: asset.note.to_string(),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIRST: &[u8] =
        include_bytes!("../../../../crates/atelier-engine/tests/frames/first-frame.json");

    #[test]
    fn the_view_of_the_first_frame_document() {
        let doc = atelier_doc::parse_document(FIRST).unwrap();
        let solution = atelier_solver::solve(&doc).unwrap();
        let supplied: BTreeSet<String> =
            ["22343787815f66ea30982aea9587cfc304486c450cd3c4dda95f00b2a6cb7dec".to_owned()].into();
        let view =
            DocumentView::of(&doc, &solution, Path::new("/x/first-frame.json"), &supplied).unwrap();
        assert_eq!(view.name, "first-frame.json");
        assert_eq!(view.state_hash.len(), 64);
        assert_eq!((view.film.first_frame, view.film.end_frame), (0, 60));
        assert_eq!(view.film.duration, "00:02:00");
        assert_eq!(view.film.genre, "brand");
        assert!(view.film.tempo.is_none());
        // No scene nodes: the film is the one row.
        assert_eq!(view.scenes.len(), 1);
        assert_eq!(view.scenes[0].id, "film");
        assert_eq!(view.scenes[0].span, "0:00 – 0:02");
        let ids: Vec<&str> = view.layers.iter().map(|l| l.id.as_str()).collect();
        assert_eq!(ids, ["fade", "mark"]);
        let mark = &view.layers[1];
        assert_eq!(mark.primitive, "mark@1");
        assert_eq!(mark.text_role, "none");
        assert_eq!((mark.first_frame, mark.end_frame), (0, 60));
        assert_eq!(mark.props["size"], PropValue::Px(240));
        let fade = &view.layers[0];
        assert_eq!((fade.first_frame, fade.end_frame), (42, 60));
        assert_eq!(fade.motions[0].role, "enter");
        assert_eq!(fade.motions[0].curve, "ease.glide");
        assert_eq!(view.assets.len(), 1);
        assert!(view.assets[0].supplied);
        assert_eq!(view.assets[0].kind, "vector");
        let none = DocumentView::of(&doc, &solution, Path::new("x"), &BTreeSet::new()).unwrap();
        assert!(!none.assets[0].supplied);
    }

    #[test]
    fn the_schema_has_the_three_parts_and_no_null() {
        let schema = json_schema().unwrap();
        let defs = schema["$defs"].as_object().unwrap();
        for t in [
            "Projection",
            "Command",
            "Layout",
            "DocumentView",
            "PropValue",
            "ShownFrame",
        ] {
            assert!(defs.contains_key(t), "{t}");
        }
        let text = schema.to_string();
        assert!(!text.contains("\"null\""), "{text}");
        // A command round-trips through its tag.
        let open = Command::Open {
            path: "a.json".into(),
            assets: vec!["b.svg".into()],
        };
        let json = serde_json::to_string(&open).unwrap();
        assert_eq!(
            json,
            r#"{"kind":"open","path":"a.json","assets":["b.svg"]}"#
        );
        assert_eq!(serde_json::from_str::<Command>(&json).unwrap(), open);
        assert_eq!(
            serde_json::from_str::<Command>(r#"{"kind":"step","frames":-10}"#).unwrap(),
            Command::Step { frames: -10 }
        );
    }
}
