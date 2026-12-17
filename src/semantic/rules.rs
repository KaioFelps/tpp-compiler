use crate::semantic::{SemanticAnalyser, ast::Program};

pub type SemanticRuleFn = fn(&mut SemanticAnalyser, &Program);

pub struct SemanticRule {
    pub name: &'static str,
    pub check: SemanticRuleFn,
}

inventory::collect!(SemanticRule);

pub fn get_semantic_rules() -> Vec<SemanticRuleFn> {
    inventory::iter::<SemanticRule>.into_iter().map(|r| r.check).collect()
}

#[macro_export]
macro_rules! register_semantic_rule {
    ($func:path) => {
        inventory::submit! {
            $crate::semantic::rules::SemanticRule {
                name: stringify!($func),
                check: $func,
            }
        }
    };
}
