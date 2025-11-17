//! Lucid - x86_64 Full-System Snapshot Fuzzer Powered by Bochs
//!
//! This library exposes the core fuzzing components for use in tests
//! and potentially as a library for other tools.
//!
//! SPDX-License-Identifier: MIT
//! Copyright (c) 2025 h0mbre

// Export macros first (they need to be before other modules that use them)
#[macro_use]
pub mod misc;

pub mod config;
pub mod corpus;
pub mod elf;
pub mod err;
pub mod mutators;

// Re-export commonly used types
pub use config::Config;
pub use corpus::Corpus;
pub use elf::{parse_elf, Elf, ElfHeader, ProgramHeader, SectionHeader};
pub use err::LucidErr;
