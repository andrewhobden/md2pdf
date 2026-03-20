use pulldown_cmark::{Event, Parser};

pub fn parse_markdown(markdown: &str) -> Vec<Event<'_>> {
    let parser = Parser::new(markdown);
    parser.collect()
}
