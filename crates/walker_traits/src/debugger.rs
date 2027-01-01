use core::fmt::Formatter;
pub trait DebuggerWalker<CTX> {
    fn fmt_current(&self, ctx: &CTX, f: &mut Formatter<'_>) -> core::fmt::Result;
}
