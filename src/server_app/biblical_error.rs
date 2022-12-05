//! Custom Error used for better description and handling of both recoverable and unrecoverable errors
use std::error::Error;
use std::fmt::{Debug, Display, Formatter};
use std::option::Option;
use ErrorType::*;

/// Preferred structure to indicate an error during execution
#[derive(Debug)]
pub struct BiblicalError {
    pub err_type: ErrorType,
    pub comment: Option<String>,
    pub info: String,
}

#[derive(Debug, Clone)]
pub enum ErrorType {
    Other,
}

impl Display for BiblicalError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let string = match &self.comment {
            None => {
                format!(
                    "Error Type: {:?}, {}: No comment",
                    self.err_type.clone(),
                    self.info
                )
            }
            Some(comment) => {
                format!(
                    "Error Type: {:?}, {}: {}",
                    self.err_type.clone(),
                    self.info,
                    comment
                )
            }
        };
        write!(f, "{}", string)
    }
}

impl BiblicalError {
    /// Creates a BiblicalError from an existing Error, and optionally a comment
    pub fn new<T: Error>(error: T, comment: &str) -> BiblicalError {
        let comment = match comment.is_empty() {
            true => None,
            false => Some(comment.to_string()),
        };

        let err_type = Other;
        
        //Debug
        //println!("BIBLICAL ERROR! {}", error.to_string());
        //println!("Comment: {:?}", comment);
        BiblicalError {
            err_type,
            comment,
            info: error.to_string(),
        }
    }
}

/// Alternative Error with a custom message to display
pub struct CustomError {

}

impl Debug for CustomError {
    fn fmt(&self, _f: &mut Formatter<'_>) -> std::fmt::Result {
        Ok(())
    }
}

impl Display for CustomError {
    fn fmt(&self, _f: &mut Formatter<'_>) -> std::fmt::Result {
        Ok(())
    }
}

impl Error for CustomError {}
