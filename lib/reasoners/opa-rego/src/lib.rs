//  LIB.rs
//    by Lut99
//
//  Created:
//    11 Oct 2024, 16:35:23
//  Last edited:
//    06 May 2025, 12:50:19
//  Auto updated?
//    Yes
//
//  Description:
//
#![doc = include_str!("../README.md")]

pub mod opa_client;

pub mod reasonerconn;

// Re-export the main types for easy access
pub use reasonerconn::{
    OpaClientApi, OpaError, OpaRegoReasonerConnector, Subject, Object
};
