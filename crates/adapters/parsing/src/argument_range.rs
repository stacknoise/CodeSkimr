//! The fewest and the most arguments a call of a callable can pass (ADR 0191).
//!
//! Read from the header of the declaration with the markers of the pack: nothing is evaluated.
//! Whatever is not clear gives no range, and a symbol without a range is never ruled out.

use codeskimr_domain::signature_parameters;

use crate::consts::{CALL_OPEN, NAME_JOINER, TYPE_LIST_CLOSE, TYPE_LIST_OPEN};
use crate::manifest::ArgumentRules;

impl ArgumentRules {
    /// The range for the callable `name` whose header is `signature`: the number of parameters
    /// without a default, and the number of all of them (`None` if one is variadic). `(None, None)`
    /// if the header does not show the parameter list behind the name.
    pub fn range(&self, name: &str, signature: &str) -> (Option<u16>, Option<u16>) {
        let Some(list) = list_of(name, signature) else {
            return (None, None);
        };
        let all = signature_parameters(list);
        // An extension method is also called in its static form, which passes the receiver as an
        // extra first argument: its range reaches one further. An attribute may stand in front of
        // the marker, so the first parameter only has to contain it.
        let receiver = all.first().is_some_and(|first| self.is_receiver(first));
        let counted: Vec<&String> = all.iter().skip(usize::from(receiver)).collect();
        let required = counted
            .iter()
            .filter(|parameter| !self.has_default(parameter) && !self.is_variadic(parameter))
            .count();
        let most = (!counted.iter().any(|parameter| self.is_variadic(parameter)))
            .then_some(counted.len() + usize::from(receiver));
        (
            u16::try_from(required).ok(),
            most.and_then(|n| u16::try_from(n).ok()),
        )
    }

    /// Whether the callable `name` with the header `signature` is an extension method: its first
    /// parameter carries the receiver marker of the pack.
    pub fn is_extension(&self, name: &str, signature: &str) -> bool {
        list_of(name, signature)
            .and_then(|list| signature_parameters(list).into_iter().next())
            .is_some_and(|first| self.is_receiver(&first))
    }

    fn is_receiver(&self, parameter: &str) -> bool {
        self.receiver
            .iter()
            .any(|marker| parameter.contains(marker.as_str()))
    }

    fn is_variadic(&self, parameter: &str) -> bool {
        self.variadic.iter().any(|marker| {
            parameter.starts_with(marker.as_str()) || parameter.contains(marker.as_str())
        })
    }

    fn has_default(&self, parameter: &str) -> bool {
        self.defaults
            .iter()
            .any(|marker| parameter.contains(marker.as_str()))
    }
}

/// `rest` without a list of type parameters at its start (`<T, U>(a)` gives `(a)`), also if the
/// lists are nested (`<T, List<U>>`); a text that does not start with one is returned as it is.
fn without_type_list(rest: &str) -> &str {
    if !rest.starts_with(TYPE_LIST_OPEN) {
        return rest;
    }
    let mut depth = usize::default();
    for (at, c) in rest.char_indices() {
        if c == TYPE_LIST_OPEN {
            depth += 1;
        } else if c == TYPE_LIST_CLOSE {
            depth = depth.saturating_sub(1);
            if depth == 0 {
                return rest.get(at + c.len_utf8()..).unwrap_or_default();
            }
        }
    }
    rest
}

/// The text from the opening parenthesis behind the name (and behind a list of type parameters):
/// the name must be followed by it.
fn list_of<'s>(name: &str, signature: &'s str) -> Option<&'s str> {
    // An empty name (a declaration that the parser repaired) matches everywhere without moving on.
    if name.is_empty() {
        return None;
    }
    let mut from = 0;
    while let Some(found) = signature.get(from..)?.find(name) {
        let at = from + found;
        let after = at + name.len();
        let before_ok = signature
            .get(..at)
            .and_then(|head| head.chars().next_back())
            .is_none_or(|c| !(c.is_alphanumeric() || c == NAME_JOINER));
        let list = signature.get(after..).map(without_type_list)?;
        if before_ok && list.starts_with(CALL_OPEN) {
            return Some(list);
        }
        from = after;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rules() -> ArgumentRules {
        ArgumentRules {
            variadic: vec!["params ".to_owned()],
            defaults: vec![" = ".to_owned()],
            receiver: vec!["this ".to_owned()],
        }
    }

    #[test]
    fn plain_parameters_give_one_exact_number() {
        assert_eq!(
            rules().range("Add", "public int Add(int a, int b)"),
            (Some(2), Some(2))
        );
        assert_eq!(rules().range("Run", "void Run()"), (Some(0), Some(0)));
    }

    #[test]
    fn an_empty_name_gives_no_range_and_does_not_loop() {
        assert_eq!(rules().range("", "void F(int a)"), (None, None));
        assert!(!rules().is_extension("", "static int Neg(this string s)"));
    }

    #[test]
    fn a_default_lowers_the_fewest_and_a_variadic_takes_away_the_most() {
        assert_eq!(
            rules().range("F", "void F(int a, int b = 3)"),
            (Some(1), Some(2))
        );
        assert_eq!(
            rules().range("F", "void F(int a, params int[] rest)"),
            (Some(1), None)
        );
    }

    #[test]
    fn only_a_receiver_in_the_first_parameter_makes_an_extension_method() {
        let is = |name, header| rules().is_extension(name, header);
        assert!(is("Neg", "public static int Neg(this IClause c, int x)"));
        assert!(is("Neg", "static int Neg([NotNull] this string s)"));
        assert!(!is("Neg", "public static int Neg(IClause c, int x)"));
        assert!(!is("Neg", "static int Neg(int x, this string s)"));
        assert!(!is("Neg", "int Neg"));
    }

    #[test]
    fn a_list_of_type_parameters_behind_the_name_does_not_hide_the_parameters() {
        let is = |name, header| rules().is_extension(name, header);
        assert!(is(
            "Null",
            "public static T Null<T>(this IClause c, T input) where T : class"
        ));
        assert!(is("Pick", "static U Pick<T, List<U>>(this IClause c)"));
        assert!(!is("Null", "public static T Null<T>(IClause c, T input)"));
        assert_eq!(
            rules().range(
                "Null",
                "public static T Null<T>(this IClause c, T input, string n)"
            ),
            (Some(2), Some(3))
        );
    }

    #[test]
    fn an_unclosed_list_of_type_parameters_gives_no_range() {
        assert_eq!(rules().range("F", "void F<T"), (None, None));
    }

    #[test]
    fn the_receiver_of_an_extension_method_may_also_be_passed_as_an_argument() {
        // `c.Neg(1)` passes one argument, `Ext.Neg(c, 1)` two.
        let cases = [
            (
                "public static int Neg(this IClause c, int x)",
                (Some(1), Some(2)),
            ),
            (
                "static int Neg([NotNull] this string s, int x = 1)",
                (Some(0), Some(2)),
            ),
        ];
        for (header, expected) in cases {
            assert_eq!(rules().range("Neg", header), expected, "{header}");
        }
    }

    #[test]
    fn an_attribute_in_front_and_a_nested_list_do_not_confuse_the_count() {
        let header = "[Obsolete(\"x\")] public Func<int, int> Make(Func<int, int> f, int n)";
        assert_eq!(rules().range("Make", header), (Some(2), Some(2)));
    }

    #[test]
    fn a_header_without_the_name_and_a_list_gives_no_range() {
        assert_eq!(
            rules().range("Add", "public static Foo operator +(Foo a, Foo b)"),
            (None, None)
        );
    }
}
