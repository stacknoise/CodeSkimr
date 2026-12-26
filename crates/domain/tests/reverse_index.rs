//! The reverse index: direct and transitive usages, cycles, tests, order.

#[cfg(test)]
mod tests {
    use codeskimr_domain::{
        Confidence, Direction, FileId, Impact, Position, Reached, Reference, ReferenceId,
        ReferenceKind, ReverseIndex, Span, SymbolId, UsageQuery,
    };

    fn reference(id: u64, from: u64, to: u64, kind: ReferenceKind) -> Reference {
        let position = Position {
            line: u32::try_from(id).unwrap(),
            column: 0,
        };
        Reference {
            id: ReferenceId::new(id),
            from: SymbolId::new(from),
            to: SymbolId::new(to),
            file: FileId::new(1),
            span: Span::new(position, position).unwrap(),
            kind,
            confidence: Confidence::Certain,
            verified: false,
        }
    }

    fn call(id: u64, from: u64, to: u64) -> Reference {
        reference(id, from, to, ReferenceKind::Call)
    }

    fn query(symbol: u64, direction: Direction, depth: u32) -> UsageQuery {
        UsageQuery {
            symbol: SymbolId::new(symbol),
            direction,
            depth,
            include_tests: true,
        }
    }

    fn ids(index: &ReverseIndex, query: &UsageQuery) -> Vec<(u32, u64)> {
        index
            .usages(query)
            .iter()
            .map(|usage| (usage.depth, usage.reference.id.get()))
            .collect()
    }

    /// 1 -> 2 -> 3 -> 4, and 5 -> 3.
    fn chain() -> ReverseIndex {
        ReverseIndex::new([
            call(10, 1, 2),
            call(11, 2, 3),
            call(12, 3, 4),
            call(13, 5, 3),
        ])
    }

    #[test]
    fn incoming_depth_one_lists_the_direct_references_only() {
        let found = ids(&chain(), &query(3, Direction::Incoming, 1));
        assert_eq!(found, [(1, 11), (1, 13)]);
    }

    #[test]
    fn incoming_depth_two_adds_the_users_of_the_users() {
        let found = ids(&chain(), &query(3, Direction::Incoming, 2));
        assert_eq!(found, [(1, 11), (1, 13), (2, 10)]);
    }

    #[test]
    fn outgoing_follows_what_the_symbol_uses() {
        let found = ids(&chain(), &query(2, Direction::Outgoing, 5));
        assert_eq!(found, [(1, 11), (2, 12)]);
    }

    #[test]
    fn cycles_end_and_a_reference_shows_up_once() {
        let index = ReverseIndex::new([call(10, 1, 2), call(11, 2, 1), call(12, 1, 1)]);
        let found = ids(&index, &query(1, Direction::Incoming, 9));
        assert_eq!(found, [(1, 11), (1, 12), (2, 10)]);
    }

    #[test]
    fn tests_count_only_when_asked() {
        let index = ReverseIndex::new([call(10, 1, 3), reference(11, 2, 3, ReferenceKind::Test)]);
        let mut question = query(3, Direction::Incoming, 1);
        assert_eq!(ids(&index, &question), [(1, 10), (1, 11)]);
        question.include_tests = false;
        assert_eq!(ids(&index, &question), [(1, 10)]);
    }

    #[test]
    fn reached_lists_each_symbol_once_nearest_first() {
        let index = ReverseIndex::new([
            call(10, 1, 2),
            call(11, 3, 2),
            call(12, 1, 3),
            call(13, 4, 1),
        ]);
        let reached = index.reached(&query(2, Direction::Incoming, 5));
        let ordered: Vec<(u64, u32)> = reached
            .iter()
            .map(|Reached { symbol, depth, .. }| (symbol.get(), *depth))
            .collect();
        assert_eq!(ordered, [(1, 1), (3, 1), (4, 2)]);
    }

    fn probable(id: u64, from: u64, to: u64) -> Reference {
        Reference {
            confidence: Confidence::Probable,
            ..call(id, from, to)
        }
    }

    fn reached_ids(impact: &Impact) -> Vec<(u64, u32)> {
        impact
            .reached
            .iter()
            .map(|Reached { symbol, depth, .. }| (symbol.get(), *depth))
            .collect()
    }

    #[test]
    fn a_sure_walk_does_not_go_on_from_a_symbol_that_a_probable_reference_reached() {
        let index = ReverseIndex::new([call(10, 1, 2), probable(11, 3, 2), call(12, 4, 3)]);
        let impact = index.reached_sure(&query(2, Direction::Incoming, 5));
        assert_eq!(reached_ids(&impact), [(1, 1), (3, 1)]);
        assert_eq!(impact.probable_end, 1);
        let all = index.reached(&query(2, Direction::Incoming, 5));
        assert_eq!(all.len(), 3);
    }

    #[test]
    fn a_symbol_that_a_sure_reference_also_reached_in_the_same_step_is_followed() {
        let index = ReverseIndex::new([probable(10, 3, 2), call(11, 3, 2), call(12, 4, 3)]);
        let impact = index.reached_sure(&query(2, Direction::Incoming, 5));
        assert_eq!(reached_ids(&impact), [(3, 1), (4, 2)]);
        assert_eq!(impact.probable_end, 0);
    }

    #[test]
    fn a_sure_walk_over_sure_references_equals_the_full_walk() {
        let index = chain();
        let question = query(3, Direction::Incoming, 5);
        let impact = index.reached_sure(&question);
        assert_eq!(impact.reached, index.reached(&question));
        assert_eq!(impact.probable_end, 0);
    }

    #[test]
    fn the_usage_count_leaves_out_references_of_kind_test() {
        let index = ReverseIndex::new([call(10, 1, 3), reference(11, 2, 3, ReferenceKind::Test)]);
        assert_eq!(index.usage_count(SymbolId::new(3)), 1);
    }

    #[test]
    fn zero_depth_and_unknown_symbols_find_nothing() {
        let index = chain();
        assert_eq!(index.usages(&query(3, Direction::Incoming, 0)).len(), 0);
        assert_eq!(index.usages(&query(99, Direction::Incoming, 3)).len(), 0);
    }

    #[test]
    fn counts_and_order_do_not_depend_on_the_input_order() {
        let forward = ReverseIndex::new([call(10, 1, 3), call(11, 2, 3)]);
        let backward = ReverseIndex::new([call(11, 2, 3), call(10, 1, 3)]);
        let question = query(3, Direction::Incoming, 1);
        assert_eq!(forward.usages(&question), backward.usages(&question));
        assert_eq!(forward.usage_count(SymbolId::new(3)), 2);
        assert_eq!(forward.len(), 2);
        assert_eq!(ReverseIndex::default().len(), 0);
    }

    #[test]
    fn a_symbol_reached_twice_is_listed_once_and_both_references_show() {
        let index = ReverseIndex::new([
            call(10, 2, 1),
            call(11, 3, 1),
            call(12, 4, 2),
            call(13, 4, 3),
        ]);
        let question = query(1, Direction::Incoming, 3);
        assert_eq!(ids(&index, &question), [(1, 10), (1, 11), (2, 12), (2, 13)]);
        assert_eq!(index.reached(&question).len(), 3);
    }

    #[test]
    fn tests_are_left_out_at_later_steps_too() {
        let index = ReverseIndex::new([call(10, 2, 1), reference(11, 3, 2, ReferenceKind::Test)]);
        let mut question = query(1, Direction::Incoming, 3);
        assert_eq!(ids(&index, &question), [(1, 10), (2, 11)]);
        question.include_tests = false;
        assert_eq!(ids(&index, &question), [(1, 10)]);
    }

    fn verified_call(id: u64, from: u64, to: u64) -> Reference {
        Reference {
            verified: true,
            ..call(id, from, to)
        }
    }

    #[test]
    fn a_symbol_is_verified_only_if_a_whole_path_of_verified_references_reaches_it() {
        // 2 and 3 use 1 (3 only through unchecked), 4 uses 2 (verified), 5 uses 3 (verified).
        let index = ReverseIndex::new([
            verified_call(10, 2, 1),
            call(11, 3, 1),
            verified_call(12, 4, 2),
            verified_call(13, 5, 3),
        ]);
        let reached = index.reached(&query(1, Direction::Incoming, 5));
        let verified: Vec<(u64, bool)> = reached
            .iter()
            .map(|r| (r.symbol.get(), r.verified))
            .collect();
        assert_eq!(verified, [(2, true), (4, true), (3, false), (5, false)]);
    }

    #[test]
    fn one_verified_reference_in_the_same_step_makes_the_symbol_verified() {
        let index = ReverseIndex::new([call(10, 2, 1), verified_call(11, 2, 1)]);
        let reached = index.reached(&query(1, Direction::Incoming, 1));
        assert_eq!(reached.len(), 1);
        assert!(reached[0].verified);
    }

    #[test]
    fn verified_usages_come_first_then_the_steps_and_positions() {
        // Step 1: 10 (unchecked) and 11 (verified); step 2: 12 (verified) and 13 (unchecked).
        let index = ReverseIndex::new([
            call(10, 2, 1),
            verified_call(11, 3, 1),
            verified_call(12, 4, 2),
            call(13, 5, 3),
        ]);
        assert_eq!(
            ids(&index, &query(1, Direction::Incoming, 2)),
            [(1, 11), (2, 12), (1, 10), (2, 13)]
        );
    }

    #[test]
    fn without_a_verified_reference_the_order_is_the_steps_and_positions() {
        let index = ReverseIndex::new([call(10, 2, 1), call(11, 3, 2), call(12, 4, 1)]);
        assert_eq!(
            ids(&index, &query(1, Direction::Incoming, 2)),
            [(1, 10), (1, 12), (2, 11)]
        );
    }
}
