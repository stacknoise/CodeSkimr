use codeskimr_domain::{Position, QualifiedName, Span};

use super::{CheckedCallable, FileCheckData};
use crate::consts::CHECK_DATA_FORMAT;
use crate::conventions::Marks;

fn span(from: (u32, u32), to: (u32, u32)) -> Span {
    let position = |(line, column)| Position { line, column };
    Span::new(position(from), position(to)).expect("span")
}

fn callable(name: &str) -> CheckedCallable {
    CheckedCallable {
        symbol: QualifiedName::new(name).expect("name"),
        span: span((3, 4), (30, 1)),
        lines: 28,
        cognitive: Some(16),
        parameters: Some(0),
        literals: Some(2),
        literal_lines: vec![5, 9],
        plain_constructor: false,
        is_constructor: true,
        plain_mapping: true,
        excused: Marks {
            copy: true,
            parameters: false,
        },
    }
}

fn data() -> FileCheckData {
    let mut bare = callable("demo::free");
    bare.cognitive = None;
    bare.parameters = None;
    bare.literals = None;
    bare.literal_lines.clear();
    bare.is_constructor = false;
    bare.plain_mapping = false;
    bare.plain_constructor = true;
    bare.excused = Marks {
        copy: false,
        parameters: true,
    };
    let mut large = callable("demo::Wide::méthode");
    large.lines = u32::MAX;
    large.span = span((0, 0), (u32::MAX, u32::MAX));
    large.literal_lines = vec![0, 127, 128, 16_384, u32::MAX];
    FileCheckData {
        callables: vec![callable("demo::Item::run"), bare, large],
    }
}

#[test]
fn a_block_gives_back_the_data_it_was_made_of() {
    let data = data();
    assert_eq!(FileCheckData::decode(&data.encode()), Some(data));
}

#[test]
fn a_file_without_callables_is_a_block_of_two_bytes() {
    let none = FileCheckData::default();
    assert_eq!(none.encode(), vec![CHECK_DATA_FORMAT, 0]);
    assert_eq!(FileCheckData::decode(&none.encode()), Some(none));
}

#[test]
fn a_block_of_another_format_is_not_read() {
    let mut block = data().encode();
    block[0] = CHECK_DATA_FORMAT + 1;
    assert_eq!(FileCheckData::decode(&block), None);
}

#[test]
fn a_cut_block_is_not_read_at_any_length() {
    let block = data().encode();
    for length in 0..block.len() {
        assert_eq!(FileCheckData::decode(&block[..length]), None, "{length}");
    }
}

#[test]
fn a_block_with_bytes_left_over_is_not_read() {
    let mut block = data().encode();
    block.push(0);
    assert_eq!(FileCheckData::decode(&block), None);
}

#[test]
fn a_block_that_claims_more_than_it_holds_is_not_read() {
    let block = [CHECK_DATA_FORMAT, 0xff, 0xff, 0xff, 0xff, 0x0f];
    assert_eq!(FileCheckData::decode(&block), None);
}

#[test]
fn the_largest_figures_survive_the_block() {
    let mut big = callable("demo::Big::run");
    big.cognitive = Some(u32::MAX);
    big.parameters = Some(u32::MAX);
    big.literals = Some(u32::MAX);
    let data = FileCheckData {
        callables: vec![big],
    };
    assert_eq!(FileCheckData::decode(&data.encode()), Some(data));
}

#[test]
fn a_number_of_six_bytes_is_not_read() {
    let block = [CHECK_DATA_FORMAT, 0x80, 0x80, 0x80, 0x80, 0x80, 0x01];
    assert_eq!(FileCheckData::decode(&block), None);
}

#[test]
fn a_name_that_is_no_text_or_is_empty_is_not_read() {
    let mut block = FileCheckData {
        callables: vec![callable("ab")],
    }
    .encode();
    // format byte, count 1, name length 2, then the two bytes of the name
    block[3] = 0xff;
    assert_eq!(FileCheckData::decode(&block), None);
    block[2] = 0;
    block.drain(3..5);
    assert_eq!(FileCheckData::decode(&block), None);
}
