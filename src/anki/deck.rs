use crate::anki::card::{Card, Image};
use crate::error::Error;
use crate::error::Error::Unimplemented;

pub struct Deck {
    cards: Vec<Card>,
    images: Vec<Image>,
}

impl Deck {
    pub fn new() -> Self {
        Self {
            cards: Vec::new(),
            images: Vec::new(),
        }
    }

    pub fn package(&self) -> Result<(), Error> {
        Err(Unimplemented("apkg generation".to_string()))
    }
}
