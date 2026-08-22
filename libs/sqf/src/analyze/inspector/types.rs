//! Lint-facing view of the types the inspector infers
//!
//! The inspector already works out what every expression can evaluate to, but it only ever used
//! that to report its own issues. This exposes the same information to lints, without exposing
//! [`GameValue`] itself, which carries tracked values and nil provenance that lints have no
//! business reading.
//!
//! Inference is driven by the Arma wiki, which is neither complete nor always current, so a lint
//! that reads a type has to cope with not being told one. [`Certainty`] makes that structural: an
//! unknown type is a distinct answer from a known-negative one, and neither can be mistaken for
//! the other by writing an `==`.

use std::{
    collections::HashMap,
    hash::{Hash, Hasher},
    ops::Range,
};

use indexmap::IndexSet;

use super::game_value::GameValue;

/// The answer to a type question
///
/// `Unknown` is not a failure. It is the normal answer whenever the wiki did not describe a
/// command, described it incompletely, or the value genuinely could be several things. Lints
/// should act on `Yes` or `No` and do nothing on `Unknown`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Certainty {
    /// The expression always evaluates to the type asked about
    Yes,
    /// The expression never evaluates to the type asked about
    No,
    /// Not enough is known to say either way
    Unknown,
}

impl Certainty {
    #[must_use]
    /// Only true for [`Certainty::Yes`], so `Unknown` never reads as a positive
    pub const fn is_yes(self) -> bool {
        matches!(self, Self::Yes)
    }

    #[must_use]
    /// Only true for [`Certainty::No`], so `Unknown` never reads as a negative
    pub const fn is_no(self) -> bool {
        matches!(self, Self::No)
    }

    #[must_use]
    pub const fn is_unknown(self) -> bool {
        matches!(self, Self::Unknown)
    }
}

/// An SQF type, without any of the value tracking [`GameValue`] carries
///
/// This mirrors [`GameValue`]'s variants one for one. Keeping it a separate enum means lints get a
/// stable vocabulary, and that adding a variant to [`GameValue`] fails to compile here rather than
/// silently going unclassified.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SqfType {
    /// The top of the lattice, and what an unmapped command evaluates to
    Anything,
    Assignment,
    Array,
    Boolean,
    Code,
    Config,
    Control,
    DiaryRecord,
    Display,
    ForType,
    Group,
    HashMap,
    IfType,
    Location,
    Namespace,
    Number,
    /// `nil`
    Nothing,
    Object,
    ScriptHandle,
    Side,
    String,
    StructuredText,
    SwitchType,
    Task,
    TeamMember,
    WhileType,
    WithType,
}

impl GameValue {
    #[must_use]
    /// Drop the tracked value and keep only the type
    pub const fn sqf_type(&self) -> SqfType {
        match self {
            Self::Anything => SqfType::Anything,
            Self::Assignment => SqfType::Assignment,
            Self::Array(..) => SqfType::Array,
            Self::Boolean(_) => SqfType::Boolean,
            Self::Code(_) => SqfType::Code,
            Self::Config => SqfType::Config,
            Self::Control => SqfType::Control,
            Self::DiaryRecord => SqfType::DiaryRecord,
            Self::Display => SqfType::Display,
            Self::ForType(_) => SqfType::ForType,
            Self::Group => SqfType::Group,
            Self::HashMap => SqfType::HashMap,
            Self::IfType => SqfType::IfType,
            Self::Location => SqfType::Location,
            Self::Namespace => SqfType::Namespace,
            Self::Number(_) => SqfType::Number,
            Self::Nothing(_) => SqfType::Nothing,
            Self::Object => SqfType::Object,
            Self::ScriptHandle => SqfType::ScriptHandle,
            Self::Side => SqfType::Side,
            Self::String(_) => SqfType::String,
            Self::StructuredText => SqfType::StructuredText,
            Self::SwitchType => SqfType::SwitchType,
            Self::Task => SqfType::Task,
            Self::TeamMember => SqfType::TeamMember,
            Self::WhileType => SqfType::WhileType,
            Self::WithType => SqfType::WithType,
        }
    }
}

#[derive(Clone, Default)]
/// What each expression in a file can evaluate to, keyed by [`crate::Expression::span`]
///
/// Built once while the inspector walks a file and hung off the root [`crate::Statements`], so it
/// is produced and invalidated with the parse rather than recomputed per lint.
pub struct TypeMap {
    spans: HashMap<Range<usize>, IndexSet<SqfType>>,
}

// A file's worth of spans is far too much to print inside a `Statements`, which is debug printed
// whole by the inspector's snapshot tests. Summarise instead; `possible` is there for looking at
// an individual span.
impl std::fmt::Debug for TypeMap {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "TypeMap({} spans)", self.spans.len())
    }
}

// The map is derived entirely from the statements it describes, so it carries no identity of its
// own: two `Statements` that are otherwise equal describe the same code and so the same types.
// `Statements` needs `Hash`/`Eq` for the inspector's own `IndexSet<Expression>` bookkeeping, and
// a `HashMap` is neither.
impl Hash for TypeMap {
    fn hash<H: Hasher>(&self, _state: &mut H) {}
}
impl PartialEq for TypeMap {
    fn eq(&self, _other: &Self) -> bool {
        true
    }
}
impl Eq for TypeMap {}

impl TypeMap {
    pub(crate) fn record<'a>(
        &mut self,
        span: Range<usize>,
        values: impl Iterator<Item = &'a GameValue>,
    ) {
        // An expression can be walked more than once, by a loop body's trial run or by the orphan
        // scope pass. Union rather than replace: a value that was possible on either walk is
        // possible, and widening can only ever move an answer towards `Unknown`.
        self.spans
            .entry(span)
            .or_default()
            .extend(values.map(GameValue::sqf_type));
    }

    #[must_use]
    /// Whether the expression at `span` evaluates to `what`
    ///
    /// `span` is [`crate::Expression::span`] of the expression being asked about. Note that for
    /// unary and binary commands that is the command's own span, not the whole expression's.
    ///
    /// Answers `Unknown` when the span was never inferred, when the expression could be `Anything`
    /// (which includes every command the wiki does not describe), and when the possible types are
    /// mixed such that it could be `what` but need not be.
    pub fn is(&self, span: &Range<usize>, what: SqfType) -> Certainty {
        let Some(set) = self.spans.get(span) else {
            return Certainty::Unknown;
        };
        if set.is_empty() || set.contains(&SqfType::Anything) {
            return Certainty::Unknown;
        }
        if set.iter().all(|ty| *ty == what) {
            return Certainty::Yes;
        }
        if set.iter().all(|ty| *ty != what) {
            return Certainty::No;
        }
        Certainty::Unknown
    }

    #[must_use]
    /// Every type the expression at `span` could evaluate to
    ///
    /// Prefer [`TypeMap::is`]. This is for lints that need to describe what they found, and for
    /// tests; comparing the returned set by hand is how `Anything` gets misread as a real type.
    pub fn possible(&self, span: &Range<usize>) -> Option<&IndexSet<SqfType>> {
        self.spans.get(span)
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.spans.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.spans.is_empty()
    }
}
