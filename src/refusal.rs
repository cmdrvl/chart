use serde::Serialize;
use std::fmt::Display;
pub type Result<T> = std::result::Result<T, Error>;
#[derive(Debug, Serialize)]
pub struct Error {
    pub code: &'static str,
    pub message: String,
    pub next_step: &'static str,
}
macro_rules! errors {
    ($($kind:ident: $code:literal => $next:literal),+ $(,)?) => {$(
        pub const $kind: &str = $code;
    )+
    pub fn err(code: &'static str, message: impl Display) -> Error {
        Error { code, message: message.to_string(), next_step: match code { $($kind => $next,)+ _ => "Inspect chart robot-docs guide." } }
    }};
}
errors! {
    SPEC:"E_BAD_SPEC"=>"Check chart --input-schema.",
    SVG:"E_BAD_SVG"=>"Supply a static, annotated SVG.",
    PNG:"E_BAD_PNG"=>"Supply a complete PNG with valid chunk checksums.",
    DRIFT:"E_INPUT_DRIFT"=>"Restore the pinned bytes or issue a new lock.",
    UNLOCKED:"E_INPUT_NOT_LOCKED"=>"Pin this input with lock.",
    COLUMN:"E_MISSING_COLUMN"=>"Check column names against the relation header.",
    EMPTY:"E_EMPTY_DATA"=>"Provide at least one observation.",
    DUP:"E_DUPLICATE_POINT"=>"Provide unique row keys and x/series observations.",
    NUMBER:"E_NON_FINITE_VALUE"=>"Provide finite decimal values.",
    BASE:"E_TRUNCATED_BASELINE_DISALLOWED"=>"Use a zero baseline or explicitly disclose the axis break.",
    STACK:"E_NEGATIVE_STACK_VALUE"=>"Use grouped bars for signed data.",
    BLOCK:"E_ASSESS_BLOCKED"=>"Resolve the policy decision or request a watermarked draft.",
    SCALE:"E_UNSUPPORTED_AXIS_SCALE"=>"Use a single linear scale per panel.",
    TRANSFORM:"E_UNSUPPORTED_TRANSFORM"=>"Use axis-aligned translation and positive scaling.",
    IO:"E_IO"=>"Check the input and output paths.",
    DATA:"E_DATA_MISMATCH"=>"Check mark values against the relation.",
    KEY:"E_MISSING_KEY"=>"Bind each mark to an existing row.",
    UNBOUND:"E_UNBOUND_MARK"=>"Provide one bound mark per observation and metric.",
    LABEL:"E_LABEL_MISMATCH"=>"Correct the linked label.",
    DISTORT:"E_VISUAL_DISTORTION"=>"Correct the plotted geometry.",
    TRUNC:"E_TRUNCATED_BASELINE"=>"Restore the zero baseline or disclose the break.",
    MISSING:"E_MISSING_DISCLOSURE"=>"Add the required disclosure to visible text.",
    HIDDEN:"E_HIDDEN_DISCLOSURE"=>"Make the disclosure legible in the viewport.",
    BYTES:"E_BYTE_MISMATCH"=>"Re-render from the original spec and inputs.",
    NO_META:"E_PNG_METADATA_MISSING"=>"Use the original chart PNG.",
    META:"E_PNG_METADATA_MISMATCH"=>"Check the original artifact and data bindings."
}
impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Self {
        err(IO, e)
    }
}
