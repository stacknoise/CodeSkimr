//! The symbols of a snapshot with their usage counts and measured values, counted from the
//! references in the database in one pass (ADR 0081, ADR 0089). The scan counts them once and
//! stores the numbers (`symbol_statistics`, ADR 0091); this is the calculation they are made by.

use std::collections::{HashMap, HashSet};

use codeskimr_domain::{
    FileId, LanguageId, Measures, MetricKind, QualifiedName, RelativePath, SymbolFacts, SymbolId,
    SymbolName, UsageSplit, UsageTally, mark_standing_in, mark_tests,
};
use rusqlite::{Connection, params};

use crate::codec::{Cols, id_from, label_from};
use crate::error::StorageResult;
use crate::references::{Usage, reference_facts};
use crate::sql;

/// The columns of `STATISTICS_SYMBOLS`, still raw.
pub(crate) struct FactRow {
    pub(crate) id: i64,
    pub(crate) name: String,
    pub(crate) qualified: String,
    pub(crate) kind: String,
    pub(crate) parent: Option<i64>,
    pub(crate) visibility: Option<String>,
    pub(crate) file: i64,
    pub(crate) path: String,
    pub(crate) language: String,
}

// codeskimr: allow CHK-102 maps a row of the statistics query into its columns
pub(crate) fn read_fact(cols: &Cols<'_>) -> rusqlite::Result<FactRow> {
    Ok(FactRow {
        id: cols.take()?,
        name: cols.take()?,
        qualified: cols.take()?,
        kind: cols.take()?,
        parent: cols.take()?,
        visibility: cols.take()?,
        file: cols.take()?,
        path: cols.take()?,
        language: cols.take()?,
    })
}

/// A symbol without usage counts and measured values, and the file that declares it.
pub(crate) fn decode_fact(row: FactRow) -> StorageResult<(SymbolFacts, FileId)> {
    let facts = SymbolFacts {
        id: SymbolId::new(id_from(row.id)?),
        name: SymbolName::new(row.name)?,
        qualified_name: QualifiedName::new(row.qualified)?,
        kind: label_from(&row.kind)?,
        parent: row.parent.map(id_from).transpose()?.map(SymbolId::new),
        visibility: row.visibility.as_deref().map(label_from).transpose()?,
        path: RelativePath::new(row.path)?,
        language: LanguageId::new(row.language)?,
        test: false,
        overrides: false,
        entry: false,
        usage: UsageTally::default(),
        test_usage: UsageTally::default(),
        measures: Measures::default(),
    };
    Ok((facts, FileId::new(id_from(row.file)?)))
}

fn load_measures(conn: &Connection, snapshot: i64) -> StorageResult<HashMap<u64, Measures>> {
    let mut statement = conn.prepare_cached(sql::STATISTICS_METRICS)?;
    let mut rows = statement.query(params![snapshot])?;
    let mut measures: HashMap<u64, Measures> = HashMap::new();
    while let Some(row) = rows.next()? {
        let cols = Cols::new(row);
        let symbol = id_from(cols.take::<i64>()?)?;
        let kind: MetricKind = label_from(&cols.take::<String>()?)?;
        let value: f64 = cols.take()?;
        set_measure(measures.entry(symbol).or_default(), kind, value);
    }
    Ok(measures)
}

fn set_measure(measures: &mut Measures, kind: MetricKind, value: f64) {
    let slot = match kind {
        MetricKind::CyclomaticComplexity => &mut measures.complexity,
        MetricKind::Loc => &mut measures.loc,
        MetricKind::MaintainabilityIndex => &mut measures.maintainability,
        MetricKind::EfferentCoupling => &mut measures.efferent,
        MetricKind::AfferentCoupling => &mut measures.afferent,
        MetricKind::CyclomaticComplexityMax | MetricKind::Instability => return,
    };
    *slot = Some(value);
}

/// Every symbol of a snapshot with its usage counts and measured values. Test code is marked for
/// the test folders `names` first, because a usage counts for test code or for production code by
/// the symbol it comes from (issue #639).
pub(crate) fn load_facts(
    conn: &Connection,
    snapshot: i64,
    names: &[String],
) -> StorageResult<Vec<SymbolFacts>> {
    let mut measures = load_measures(conn, snapshot)?;
    let counted = reference_facts(conn, snapshot)?;
    let mut statement = conn.prepare_cached(sql::STATISTICS_SYMBOLS)?;
    let rows = statement.query_map(params![snapshot], |row| {
        let cols = Cols::new(row);
        Ok((
            read_fact(&cols)?,
            cols.take::<bool>()?,
            cols.take::<bool>()?,
        ))
    })?;
    let mut all = Vec::new();
    for row in rows {
        let (row, marked, entry) = row?;
        let (mut facts, file) = decode_fact(row)?;
        facts.test = marked || counted.test_files.contains(&file);
        facts.overrides = counted.overriding.contains(&facts.id);
        facts.entry = entry;
        facts.measures = measures.remove(&facts.id.get()).unwrap_or_default();
        all.push(facts);
    }
    mark_tests(&mut all, names);
    mark_standing_in(&mut all, &counted.bases);
    tally_usages(&mut all, &counted.usages);
    Ok(all)
}

/// Counts the usages for the symbols they point at, from test code or from production code by the
/// symbol they come from. A usage of the kind `test` comes from test code in any case; a source
/// that is not among the symbols counts as production code.
fn tally_usages(facts: &mut [SymbolFacts], usages: &[Usage]) {
    let tests: HashSet<SymbolId> = facts
        .iter()
        .filter(|fact| fact.test)
        .map(|fact| fact.id)
        .collect();
    let mut split: HashMap<SymbolId, UsageSplit> = HashMap::new();
    for usage in usages {
        let from_test = usage.test_kind || tests.contains(&usage.from);
        split
            .entry(usage.to)
            .or_default()
            .count(usage.certain, from_test);
    }
    for fact in facts {
        let counted = split.get(&fact.id).copied().unwrap_or_default();
        fact.usage = counted.production;
        fact.test_usage = counted.tests;
    }
}
