//! The names that a formula can use.

use std::collections::HashSet;

use ruff_python_ast::{
    Alias, ExceptHandler, Expr, Identifier, Parameter, Pattern, Stmt,
    visitor::{
        Visitor, walk_alias, walk_except_handler, walk_expr, walk_parameter, walk_pattern,
        walk_stmt,
    },
};

use super::source::Source;

/// What Python and Grist define. Listed with `dir(builtins)` and `dir(functions)` in Grist's engine.
const KNOWN: &str = "
rec table value user grist datetime math re
ABS ACOS ACOSH ADDRESS AND ARABIC ASIN ASINH ATAN ATAN2 ATANH AVEDEV AVERAGE AVERAGEA AVERAGEIF
AVERAGEIFS AVERAGE_WEIGHTED BINOMDIST CEILING CELL CHAR CHOOSE CLEAN CODE COLUMN COLUMNS COMBIN CONCAT
CONCATENATE CONFIDENCE CONTAINS CORREL COS COSH COUNT COUNTA COVAR CRITBINOM DATE DATEADD DATEDIF
DATEVALUE DATE_TO_XL DAY DAYS DEGREES DEVSQ DOLLAR DTIME EDATE EOMONTH EVEN EXACT EXP EXPONDIST FACT
FACTDOUBLE FALSE FDIST FIND FISHER FISHERINV FIXED FLOOR FORECAST F_DIST F_DIST_RT GCD GEOMEAN
GETPIVOTDATA HARMEAN HLOOKUP HOUR HYPERLINK HYPGEOMDIST IF IFERROR INDEX INDIRECT INT INTERCEPT ISBLANK
ISEMAIL ISERR ISERROR ISLOGICAL ISNA ISNONTEXT ISNUMBER ISOWEEKNUM ISREF ISREFLIST ISTEXT ISURL KURT
LARGE LCM LEFT LEN LN LOG LOG10 LOGINV LOGNORMDIST LOOKUP LOWER MATCH MAX MAXA MEDIAN MID MIN MINA
MINUTE MOD MODE MONTH MOONPHASE MROUND MULTINOMIAL N NA NEGBINOMDIST NETWORKDAYS NEXT NORMDIST NORMINV
NORMSDIST NORMSINV NOT NOW NUM ODD OFFSET OR PEARSON PEEK PERCENTILE PERCENTRANK PERCENTRANK_EXC
PERCENTRANK_INC PERMUT PHONE_FORMAT PI POISSON POWER PREVIOUS PROB PRODUCT PROPER QUARTILE QUOTIENT
RADIANS RAND RANDBETWEEN RANK RANK_AVG RANK_EQ RECORD REGEXEXTRACT REGEXMATCH REGEXREPLACE REPLACE REPT
REQUEST RIGHT ROMAN ROUND ROUNDDOWN ROUNDUP ROW ROWS RSQ SCHEDULE SEARCH SECOND SELF_HYPERLINK SERIESSUM
SIGN SIN SINH SKEW SLOPE SMALL SQRT SQRTPI STANDARDIZE STDEV STDEVA STDEVP STDEVPA STEYX SUBSTITUTE
SUBTOTAL SUM SUMIF SUMIFS SUMPRODUCT SUMSQ T TAN TANH TASTEME TDIST TEXT TINV TODAY TRIM TRIMMEAN TRUE
TRUNC TTEST TYPE T_INV T_INV_2T UPPER UUID VALUE VAR VARA VARP VARPA VLOOKUP WEEKDAY WEEKNUM WEIBULL
XL_TO_DATE YEAR YEARFRAC ZTEST
ArithmeticError AssertionError AttributeError BaseException BaseExceptionGroup BlockingIOError
BrokenPipeError BufferError BytesWarning ChildProcessError ConnectionAbortedError ConnectionError
ConnectionRefusedError ConnectionResetError DeprecationWarning EOFError Ellipsis EncodingWarning
EnvironmentError Exception ExceptionGroup False FileExistsError FileNotFoundError FloatingPointError
FutureWarning GeneratorExit IOError ImportError ImportWarning IndentationError IndexError
InterruptedError IsADirectoryError KeyError KeyboardInterrupt LookupError MemoryError
ModuleNotFoundError NameError None NotADirectoryError NotImplemented NotImplementedError OSError
OverflowError PendingDeprecationWarning PermissionError ProcessLookupError PythonFinalizationError
RecursionError ReferenceError ResourceWarning RuntimeError RuntimeWarning StopAsyncIteration
StopIteration SyntaxError SyntaxWarning SystemError SystemExit TabError TimeoutError True TypeError
UnboundLocalError UnicodeDecodeError UnicodeEncodeError UnicodeError UnicodeTranslateError
UnicodeWarning UserWarning ValueError Warning ZeroDivisionError __build_class__ __debug__ __doc__
__import__ __loader__ __name__ __package__ __spec__ abs aiter all anext any ascii bin bool breakpoint
bytearray bytes callable chr classmethod compile complex copyright credits delattr dict dir divmod
enumerate eval exec exit filter float format frozenset getattr globals hasattr hash help hex id input
int isinstance issubclass iter len license list locals map max memoryview min next object oct open ord
pow print property quit range repr reversed round set setattr slice sorted staticmethod str sum super
tuple type vars zip
";

/// Whether Python or Grist define this name.
pub(super) fn is_known(name: &str) -> bool {
    KNOWN.split_ascii_whitespace().any(|known| known == name)
}

/// The names that a formula defines itself.
#[derive(Default)]
pub(super) struct Defined<'a> {
    names: HashSet<&'a str>,
    /// It imports names without saying which.
    has_others: bool,
}

impl<'a> Defined<'a> {
    pub(super) fn find(source: &'a Source) -> Self {
        let mut defined = Self::default();
        defined.visit_body(&source.body);
        defined
    }

    /// Whether the formula may define this name, wherever that is.
    pub(super) fn includes(&self, name: &str) -> bool {
        self.has_others || self.names.contains(name)
    }
}

impl<'a> Visitor<'a> for Defined<'a> {
    fn visit_expr(&mut self, expression: &'a Expr) {
        if let Expr::Name(name) = expression
            && !name.ctx.is_load()
        {
            self.names.insert(name.id.as_str());
        }
        walk_expr(self, expression);
    }

    fn visit_stmt(&mut self, statement: &'a Stmt) {
        if let Stmt::FunctionDef(function) = statement {
            self.names.insert(function.name.as_str());
        }
        if let Stmt::ClassDef(class) = statement {
            self.names.insert(class.name.as_str());
        }
        walk_stmt(self, statement);
    }

    fn visit_parameter(&mut self, parameter: &'a Parameter) {
        self.names.insert(parameter.name.as_str());
        walk_parameter(self, parameter);
    }

    fn visit_alias(&mut self, alias: &'a Alias) {
        let name = alias.asname.as_ref().unwrap_or(&alias.name).as_str();
        self.has_others |= name == "*";
        // `import os.path` defines `os`.
        self.names.extend(name.split('.').next());
        walk_alias(self, alias);
    }

    fn visit_except_handler(&mut self, handler: &'a ExceptHandler) {
        let ExceptHandler::ExceptHandler(except) = handler;
        self.names
            .extend(except.name.as_ref().map(Identifier::as_str));
        walk_except_handler(self, handler);
    }

    fn visit_pattern(&mut self, pattern: &'a Pattern) {
        let name = match pattern {
            Pattern::MatchAs(pattern) => pattern.name.as_ref(),
            Pattern::MatchStar(pattern) => pattern.name.as_ref(),
            Pattern::MatchMapping(pattern) => pattern.rest(),
            Pattern::MatchValue(_)
            | Pattern::MatchSingleton(_)
            | Pattern::MatchSequence(_)
            | Pattern::MatchClass(_)
            | Pattern::MatchOr(_) => None,
        };
        self.names.extend(name.map(Identifier::as_str));
        walk_pattern(self, pattern);
    }
}
