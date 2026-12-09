//! The bank format of the main repository, which shared content follows.
//!
//! A question bank is checked against the main repository's JSON Schema,
//! `docs/formats/question-bank.v1.schema.json`, vendored unchanged in
//! `crates/library/schemas/` from `minute-jar/minute-jar` at commit
//! [`SCHEMA_COMMIT`]. `git hash-object` of the vendored file gives back
//! [`SCHEMA_BLOB`], the file's blob at that commit. To follow a new
//! upstream version, copy the file again from `main` and update both
//! constants.
//!
//! Every question and lesson card may carry its origin, which the main
//! repository adds to the bank format (minute-jar/minute-jar#140) but its
//! schema does not hold yet: origins are read and checked here, then left
//! out of what the schema checks. Content generated from a document or made
//! by a child cannot be shared, whatever the parent declares (ADR-0001); a
//! question or card without an origin was written in the editor.
//!
//! The main repository publishes no schema of a learning path yet: a path
//! is only checked to be a JSON object until it does.

use std::sync::LazyLock;

use jsonschema::Validator;
use serde_json::Value;

use crate::ItemType;

/// The commit of `minute-jar/minute-jar` the vendored schema comes from.
pub const SCHEMA_COMMIT: &str = "f52caf20bfb06629bfbeb04bafc08392f8348afd";
/// The Git blob of the vendored schema at [`SCHEMA_COMMIT`].
pub const SCHEMA_BLOB: &str = "8b02d7477bc43ab7c94d3471574b1c195dc7c52f";

static QUESTION_BANK: LazyLock<Validator> = LazyLock::new(|| {
    let schema: Value =
        serde_json::from_str(include_str!("../schemas/question-bank.v1.schema.json"))
            .expect("the vendored schema is JSON");
    jsonschema::draft202012::new(&schema).expect("the vendored schema compiles")
});

/// Why content cannot be shared.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BadContent {
    /// Not in the bank format: `at` is the JSON Pointer, within the
    /// content, of the first place that breaks it, and `reason` says how,
    /// in English.
    Format { at: String, reason: String },
    /// The questions and lesson cards whose origin cannot be shared, in
    /// the order of the content.
    Origins(Vec<Unshareable>),
}

/// A question or a lesson card whose origin cannot be shared.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unshareable {
    /// The `question`th question of the bank, from 1.
    Question { question: u32, origin: Origin },
    /// The `card`th card of the `lesson`th lesson, both from 1.
    Card {
        lesson: u32,
        card: u32,
        origin: Origin,
    },
}

/// How a question or a lesson card came to be, in the main repository's
/// words (`docs/specs/public-library.md`, Bank format additions).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Origin {
    WrittenInTheEditor,
    ImportedFromAFile,
    GeneratedFromATopic,
    GeneratedFromADocument,
    MadeByAChild,
    ImportedFromALibrary,
}

impl Origin {
    const ALL: [Origin; 6] = [
        Origin::WrittenInTheEditor,
        Origin::ImportedFromAFile,
        Origin::GeneratedFromATopic,
        Origin::GeneratedFromADocument,
        Origin::MadeByAChild,
        Origin::ImportedFromALibrary,
    ];

    /// The origin's `kind` in the bank format, and its code in refusals.
    pub fn code(self) -> &'static str {
        match self {
            Origin::WrittenInTheEditor => "written_in_the_editor",
            Origin::ImportedFromAFile => "imported_from_a_file",
            Origin::GeneratedFromATopic => "generated_from_a_topic",
            Origin::GeneratedFromADocument => "generated_from_a_document",
            Origin::MadeByAChild => "made_by_a_child",
            Origin::ImportedFromALibrary => "imported_from_a_library",
        }
    }

    fn shareable(self) -> bool {
        !matches!(self, Origin::GeneratedFromADocument | Origin::MadeByAChild)
    }
}

/// Checks that `content` is a bank or a learning path, as `kind` says, in
/// the bank format, and that every origin it carries can be shared.
pub fn check(kind: ItemType, content: &Value) -> Result<(), BadContent> {
    if !content.is_object() {
        return Err(BadContent::Format {
            at: String::new(),
            reason: "the content is not a JSON object".into(),
        });
    }
    match kind {
        ItemType::Bank => check_bank(content),
        ItemType::Path => Ok(()),
    }
}

fn check_bank(content: &Value) -> Result<(), BadContent> {
    let mut without_origins = content.clone();
    let mut unshareable = Vec::new();
    for (i, question) in elements(&mut without_origins, "questions") {
        let found = take_origin(question, || format!("/questions/{i}/origin"))?;
        if let Some(origin) = found.filter(|origin| !origin.shareable()) {
            unshareable.push(Unshareable::Question {
                question: i + 1,
                origin,
            });
        }
    }
    for (l, lesson) in elements(&mut without_origins, "lessons") {
        for (c, card) in elements(lesson, "cards") {
            let found = take_origin(card, || format!("/lessons/{l}/cards/{c}/origin"))?;
            if let Some(origin) = found.filter(|origin| !origin.shareable()) {
                unshareable.push(Unshareable::Card {
                    lesson: l + 1,
                    card: c + 1,
                    origin,
                });
            }
        }
    }
    if !unshareable.is_empty() {
        return Err(BadContent::Origins(unshareable));
    }
    match QUESTION_BANK.iter_errors(&without_origins).next() {
        Some(error) => Err(BadContent::Format {
            at: error.instance_path().as_str().to_string(),
            reason: error.to_string(),
        }),
        None => Ok(()),
    }
}

/// The elements of the array `key` of `value`, if it is one, numbered from 0.
fn elements<'a>(value: &'a mut Value, key: &str) -> impl Iterator<Item = (u32, &'a mut Value)> {
    value
        .get_mut(key)
        .and_then(Value::as_array_mut)
        .into_iter()
        .flatten()
        .zip(0..)
        .map(|(element, i)| (i, element))
}

/// Takes the origin out of a question or a card, if it has one; an origin
/// that is not `{"kind": <a known kind>, ...}` is outside the bank format,
/// at the place `at` names.
fn take_origin(
    entry: &mut Value,
    at: impl FnOnce() -> String,
) -> Result<Option<Origin>, BadContent> {
    let Some(origin) = entry
        .as_object_mut()
        .and_then(|entry| entry.remove("origin"))
    else {
        return Ok(None);
    };
    let kind = origin.get("kind").and_then(Value::as_str);
    Origin::ALL
        .into_iter()
        .find(|known| Some(known.code()) == kind)
        .map(Some)
        .ok_or_else(|| BadContent::Format {
            at: at(),
            reason: format!(
                "an origin is an object whose kind is one of {}",
                Origin::ALL.map(Origin::code).join(", ")
            ),
        })
}
