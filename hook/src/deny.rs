use regex::{Error, RegexSet, RegexSetBuilder};
use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rule {
    pattern: String,
    reason: String,
}

impl Rule {
    fn pattern(&self) -> &str {
        &self.pattern
    }

    fn reason(&self) -> &str {
        &self.reason
    }
}

pub(crate) struct Rules<'rule> {
    list: &'rule [Rule],
    set: RegexSet,
}

impl<'rule> Rules<'rule> {
    pub(crate) fn new(list: &'rule [Rule]) -> Result<Self, Error> {
        let set = RegexSetBuilder::new(list.iter().map(Rule::pattern)).build()?;
        Ok(Self { list, set })
    }

    pub(crate) fn reason(&self, command: &str) -> Option<&'rule str> {
        self.set
            .matches(command)
            .iter()
            .next()
            .and_then(|index| self.list.get(index))
            .map(Rule::reason)
    }
}
