//! ecosystem/tailwind-no-restricted-classes
//!
//! Report a class that matches one of the project's restricted patterns,
//! such as a raw palette color that a design system reserves for semantic
//! tokens. Class lists are read from `class`, `:class` (strings, template
//! literals, object keys, arrays and branches) and the string arguments of
//! class helper calls such as `cn()`, `clsx()` and `cva()`.
//!
//! Each `restrict` entry is a regular expression matched against the whole
//! class as written, variants included, so `^text-red-500$` leaves
//! `hover:text-red-500` alone while `(^|:)text-red-500$` catches both. The
//! first matching entry reports, with its `message` when it has one. The
//! rule needs no Tailwind install and checks nothing until `restrict` names
//! a pattern. A part of a class glued to an interpolation, such as `text-` in
//! `` `text-${size}` ``, is not compared.
//!
//! ## Examples
//!
//! With `restrict: [{ pattern: "^text-red-500$", message: "Use a semantic color." }]`:
//!
//! ### Invalid
//! ```vue
//! <template>
//!   <div :class="active ? 'text-red-500' : 'text-current'">Tailwind</div>
//! </template>
//! ```
//!
//! ### Valid
//! ```vue
//! <template>
//!   <div :class="active ? 'text-danger' : 'text-current'">Tailwind</div>
//! </template>
//! ```

use super::class_lists::{self, Callees, ClassList};
use crate::context::LintContext;
use crate::diagnostic::{LintDiagnostic, Severity};
use crate::markup::{MarkupContext, MarkupElement, MarkupRule, MarkupTraversal};
use crate::rule::{Rule, RuleCategory, RuleHooks, RuleMeta};
use regex::Regex;
use vize_l0::config::TailwindRestrictedClass;
use vize_l0::{String, cstr};
use vize_relief::ElementNode;

pub(super) static META: RuleMeta = RuleMeta {
    name: "ecosystem/tailwind-no-restricted-classes",
    description: "Disallow classes that match restricted patterns in Tailwind CSS class lists",
    category: RuleCategory::Ecosystem,
    fixable: false,
    default_severity: Severity::Warning,
};

const HELP: &str = "This project restricts the class. Use the class its design system provides instead, or change the rule's `restrict` option.";

/// One compiled `restrict` entry.
struct Restriction {
    pattern: Regex,
    message: Option<String>,
}

/// Implements the `ecosystem/tailwind-no-restricted-classes` lint rule.
#[derive(Default)]
pub struct TailwindNoRestrictedClasses {
    callees: Callees,
    restrict: Vec<Restriction>,
}

impl TailwindNoRestrictedClasses {
    /// Configure the helper calls whose arguments are class lists and the
    /// restricted patterns. A pattern that is not a valid regular expression
    /// restricts nothing.
    pub fn new(callees: Option<Vec<String>>, restrict: &[TailwindRestrictedClass]) -> Self {
        Self {
            callees: Callees::new(callees),
            restrict: restrict
                .iter()
                .filter_map(|entry| {
                    Some(Restriction {
                        pattern: Regex::new(&entry.pattern).ok()?,
                        message: entry.message.clone(),
                    })
                })
                .collect(),
        }
    }

    fn check(&self, ctx: &mut LintContext<'_>, element: &MarkupElement<'_>) {
        if self.restrict.is_empty() {
            return;
        }
        let source = ctx.source;
        let mut lists = Vec::new();
        class_lists::collect(source, element, &self.callees, &mut lists);
        for list in &lists {
            self.check_list(ctx, list);
        }
    }

    fn check_list(&self, ctx: &mut LintContext<'_>, list: &ClassList<'_>) {
        for (start, class) in list.complete_classes() {
            let Some(restriction) = self
                .restrict
                .iter()
                .find(|restriction| restriction.pattern.is_match(class))
            else {
                continue;
            };
            let range = list.range(start, start + class.len());
            let message = match &restriction.message {
                Some(message) => cstr!("Restricted class `{class}`: {message}"),
                None => cstr!("Restricted class `{class}`"),
            };
            let mut diagnostic =
                LintDiagnostic::warn(ctx.current_rule, message, range.start, range.end);
            if let Some(help) = ctx.help_level().process(HELP) {
                diagnostic = diagnostic.with_help(help);
            }
            ctx.report(diagnostic);
        }
    }
}

impl MarkupRule for TailwindNoRestrictedClasses {
    fn name(&self) -> &'static str {
        META.name
    }

    fn traversal(&self) -> MarkupTraversal {
        MarkupTraversal::Elements
    }

    fn enter_element<'a>(&self, ctx: &mut MarkupContext<'_, 'a>, element: &MarkupElement<'a>) {
        if ctx.is_template() {
            self.check(ctx.lint(), element);
        }
    }
}

impl Rule for TailwindNoRestrictedClasses {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn template_hooks(&self) -> RuleHooks {
        RuleHooks::ELEMENT
    }

    fn as_markup_rule(&self) -> Option<&dyn MarkupRule> {
        Some(self)
    }

    fn enter_element<'a>(&self, ctx: &mut LintContext<'a>, element: &ElementNode<'a>) {
        self.check(ctx, &MarkupElement::new(element));
    }
}

#[cfg(test)]
mod tests;
