//! Marks the functions that a list of findings names with the symbol of the newest scan, so a
//! screen can show them in the explorer.

use serde_json::Value;

/// Member of the answer that holds the findings.
const FINDINGS: &str = "findings";
/// Member of a finding or of a place that holds the qualified name of a function.
const SYMBOL: &str = "symbol";
/// Member this module adds beside a qualified name: the symbol of the newest scan, or `null`.
const SYMBOL_REF: &str = "symbol_ref";
/// Where a finding names a second function: the one a copy copies (`CHK-102`).
const COPIED: &str = "duplicate_of";

/// Sets `symbol_ref` of every finding and of the function it copies to what `resolve` answers for
/// the qualified name: the symbol, or `None` if the scan has no such symbol (no scan, an index that
/// could not be read, a file written after the scan). A finding without a copy is left alone there.
pub fn attach_symbol_refs(answer: &mut Value, resolve: &dyn Fn(&str) -> Option<Value>) {
    let Some(findings) = answer.get_mut(FINDINGS).and_then(Value::as_array_mut) else {
        return;
    };
    for finding in findings {
        attach_to(finding, resolve);
        if let Some(copied) = finding.get_mut(COPIED).filter(|place| place.is_object()) {
            attach_to(copied, resolve);
        }
    }
}

/// Sets `symbol_ref` of one object next to its `symbol`.
fn attach_to(holder: &mut Value, resolve: &dyn Fn(&str) -> Option<Value>) {
    let found = holder.get(SYMBOL).and_then(Value::as_str).and_then(resolve);
    holder[SYMBOL_REF] = found.unwrap_or(Value::Null);
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn known(name: &str) -> Option<Value> {
        (name == "A.run").then(|| json!({ "id": 1 }))
    }

    #[test]
    fn a_finding_and_the_function_it_copies_get_their_symbols() {
        let mut answer = json!({ "findings": [
            { "symbol": "A.run", "duplicate_of": { "symbol": "B.gone" } },
            { "symbol": "B.gone", "duplicate_of": { "symbol": "A.run" } },
            { "symbol": "A.run", "duplicate_of": null },
        ] });
        attach_symbol_refs(&mut answer, &known);
        let found = &answer["findings"];
        assert_eq!(found[0]["symbol_ref"]["id"], 1);
        assert!(found[0]["duplicate_of"]["symbol_ref"].is_null());
        assert!(found[1]["symbol_ref"].is_null());
        assert_eq!(found[1]["duplicate_of"]["symbol_ref"]["id"], 1);
        assert!(found[2]["duplicate_of"].is_null());
    }

    #[test]
    fn an_answer_without_findings_stays_as_it_is() {
        let mut answer = json!({ "total": 0 });
        attach_symbol_refs(&mut answer, &known);
        assert_eq!(answer, json!({ "total": 0 }));
    }
}
