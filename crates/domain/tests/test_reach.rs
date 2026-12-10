//! The reach of the tests: distance, certainty, the test and first step on the way.

#[cfg(test)]
mod tests {
    use codeskimr_domain::{
        Confidence, FileId, Position, ReachState, Reference, ReferenceId, ReferenceKind,
        ReverseIndex, Span, SymbolId, reach_from_tests,
    };

    fn edge(id: u64, from: u64, to: u64, confidence: Confidence) -> Reference {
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
            kind: ReferenceKind::Call,
            confidence,
            verified: false,
        }
    }

    fn reach(index: &ReverseIndex, tests: &[u64], depth: u32) -> Vec<(u64, u32, bool, u64, u64)> {
        let tests: Vec<SymbolId> = tests.iter().map(|id| SymbolId::new(*id)).collect();
        reach_from_tests(index, &tests, depth)
            .iter()
            .map(|row| {
                (
                    row.symbol.get(),
                    row.distance,
                    row.checked,
                    row.test.get(),
                    row.first_step.get(),
                )
            })
            .collect()
    }

    #[test]
    fn a_test_reaches_what_it_calls_and_what_that_calls() {
        let index = ReverseIndex::new([
            edge(1, 100, 2, Confidence::Certain),
            edge(2, 2, 3, Confidence::Certain),
            edge(3, 3, 4, Confidence::Certain),
        ]);
        assert_eq!(
            reach(&index, &[100], 8),
            vec![
                (2, 1, true, 100, 2),
                (3, 2, true, 100, 2),
                (4, 3, true, 100, 2)
            ]
        );
    }

    #[test]
    fn the_depth_limit_stops_the_walk() {
        let index = ReverseIndex::new([
            edge(1, 100, 2, Confidence::Certain),
            edge(2, 2, 3, Confidence::Certain),
        ]);
        assert_eq!(reach(&index, &[100], 1), vec![(2, 1, true, 100, 2)]);
    }

    #[test]
    fn a_probable_step_makes_the_way_assumed() {
        let index = ReverseIndex::new([
            edge(1, 100, 2, Confidence::Certain),
            edge(2, 2, 3, Confidence::Probable),
        ]);
        assert_eq!(
            reach(&index, &[100], 8),
            vec![(2, 1, true, 100, 2), (3, 2, false, 100, 2)]
        );
    }

    #[test]
    fn a_certain_way_wins_over_a_nearer_probable_one() {
        let index = ReverseIndex::new([
            edge(1, 100, 9, Confidence::Probable),
            edge(2, 100, 2, Confidence::Certain),
            edge(3, 2, 9, Confidence::Certain),
        ]);
        let found = reach(&index, &[100], 8);
        assert!(found.contains(&(9, 2, true, 100, 2)));
    }

    #[test]
    fn the_nearest_test_is_named_and_tests_are_not_reached() {
        let index = ReverseIndex::new([
            edge(1, 100, 101, Confidence::Certain),
            edge(2, 101, 5, Confidence::Certain),
            edge(3, 200, 5, Confidence::Certain),
        ]);
        let found = reach(&index, &[100, 101, 200], 8);
        assert_eq!(found.len(), 1);
        let (symbol, distance, checked, _, first_step) = found[0];
        assert_eq!((symbol, distance, checked, first_step), (5, 1, true, 5));
    }

    #[test]
    fn the_state_follows_the_distance() {
        assert_eq!(ReachState::of(Some(1), 2), ReachState::Direct);
        assert_eq!(ReachState::of(Some(2), 2), ReachState::Direct);
        assert_eq!(ReachState::of(Some(3), 2), ReachState::Indirect);
        assert_eq!(ReachState::of(None, 2), ReachState::NotReached);
    }
}
