use super::TailwindNoRestrictedClasses;
use crate::linter::{LintResult, Linter};
use crate::rule::RuleRegistry;
use vize_l0::config::TailwindRestrictedClass;

fn restrict(pattern: &str, message: Option<&str>) -> TailwindRestrictedClass {
    TailwindRestrictedClass {
        pattern: pattern.into(),
        message: message.map(Into::into),
    }
}

fn lint(source: &str, restricted: &[TailwindRestrictedClass]) -> LintResult {
    let mut registry = RuleRegistry::new();
    registry.register(Box::new(TailwindNoRestrictedClasses::new(None, restricted)));
    Linter::with_registry(registry).lint_template(source, "test.vue")
}

/// The reported class texts.
fn reported<'s>(source: &'s str, restricted: &[TailwindRestrictedClass]) -> Vec<&'s str> {
    lint(source, restricted)
        .diagnostics
        .iter()
        .map(|diagnostic| {
            source
                .get(diagnostic.start as usize..diagnostic.end as usize)
                .unwrap_or_default()
        })
        .collect()
}

#[test]
fn without_restrictions_nothing_is_reported() {
    assert_eq!(
        reported(r#"<div class="text-red-500">x</div>"#, &[]),
        Vec::<&str>::new()
    );
}

#[test]
fn static_and_bound_class_lists_are_checked() {
    let source = r#"<div class="text-red-500" />
<div :class="active ? 'text-red-500' : 'text-current'" />"#;
    let restricted = [restrict("^text-red-500$", Some("Use a semantic color."))];
    assert_eq!(
        reported(source, &restricted),
        ["text-red-500", "text-red-500"]
    );
    let result = lint(source, &restricted);
    assert_eq!(
        result.diagnostics[0].message,
        "Restricted class `text-red-500`: Use a semantic color."
    );
}

#[test]
fn objects_arrays_and_helper_calls_are_checked() {
    let source = r#"<div :class="[{ 'bg-black p-2': on }, cn('p-2', on && 'bg-black')]">x</div>"#;
    assert_eq!(
        reported(source, &[restrict("^bg-black$", None)]),
        ["bg-black", "bg-black"]
    );
    let result = lint(source, &[restrict("^bg-black$", None)]);
    assert_eq!(result.diagnostics[0].message, "Restricted class `bg-black`");
}

#[test]
fn patterns_match_the_whole_class_with_its_variants() {
    let source = r#"<div class="text-red-500 hover:text-red-500 text-red-50">x</div>"#;
    assert_eq!(
        reported(source, &[restrict("^text-red-500$", None)]),
        ["text-red-500"]
    );
    assert_eq!(
        reported(source, &[restrict("(^|:)text-red-500$", None)]),
        ["text-red-500", "hover:text-red-500"]
    );
}

#[test]
fn the_first_matching_entry_reports_once() {
    let restricted = [
        restrict("^text-red-", Some("first")),
        restrict("^text-", Some("second")),
    ];
    let result = lint(
        r#"<div class="text-red-500 text-blue-500">x</div>"#,
        &restricted,
    );
    let messages = result
        .diagnostics
        .iter()
        .map(|diagnostic| diagnostic.message.as_str())
        .collect::<Vec<_>>();
    assert_eq!(
        messages,
        [
            "Restricted class `text-red-500`: first",
            "Restricted class `text-blue-500`: second",
        ]
    );
}

#[test]
fn invalid_patterns_and_interpolated_fragments_restrict_nothing() {
    assert_eq!(
        reported(
            r#"<div class="text-red-500">x</div>"#,
            &[restrict("(", None)]
        ),
        Vec::<&str>::new()
    );
    assert_eq!(
        reported(
            r#"<div :class="`text-${size} text-red-500`">x</div>"#,
            &[restrict("^text-", None)]
        ),
        ["text-red-500"]
    );
}
