use thiserror::Error;

#[derive(Error, Debug)]
pub enum ConversionError {}

#[derive(Error, Debug)]
pub enum ReadError {}
