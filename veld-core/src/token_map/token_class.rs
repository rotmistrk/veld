/// Semantic token classes (LSP + common extensions).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TokenClass {
    Keyword,
    Type,
    Function,
    Variable,
    Parameter,
    Property,
    String,
    Number,
    Comment,
    Operator,
    Namespace,
    Macro,
    Label,
    Lifetime,
    Attribute,
    Punctuation,
}
