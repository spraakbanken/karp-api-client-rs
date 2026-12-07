use std::{fmt::Display, ops::BitOr};

#[derive(Debug, Clone)]
pub enum Query {
    Or(Vec<Equals>),
    Empty,
}
#[derive(Debug, Clone)]
pub struct Equals {
    pub field: String,
    pub value: String,
}

impl Equals {
    pub fn new(field: String, value: String) -> Self {
        Equals { field, value }
    }
}

impl BitOr for Equals {
    type Output = Query;
    fn bitor(self, rhs: Self) -> Self::Output {
        Query::Or(vec![self, rhs])
    }
}

impl BitOr for &Equals {
    type Output = Query;
    fn bitor(self, rhs: Self) -> Self::Output {
        Query::Or(vec![self.clone(), rhs.clone()])
    }
}

impl Display for Equals {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_fmt(format_args!("equals|{}|{}", self.field, self.value))
    }
}
