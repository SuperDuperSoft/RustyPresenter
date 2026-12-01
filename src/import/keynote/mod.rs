//! Keynote files (`.key`, Keynote 6 and later) read straight from the zip, with nothing else installed, on every
//! computer. A `.key` is a zip of `Index/*.iwa` files (protobuf messages in Snappy-compressed chunks) and a `Data/`
//! folder of pictures. This module reads them into `model::Show`: the shown slides in order, each with its master
//! slide's objects and its own, back to front, text with resolved looks, pictures by `Data/` file name, backgrounds
//! and notes. Turning that into designed slides is a separate step.
//!
//! Keynote's format is not published. The type and field numbers come from public reverse-engineering notes
//! (obriensp/iWorkFileFormat, psobot/keynote-parser, both MIT) and were checked on real files from Keynote 12 to 14;
//! only the few fields used are written here, by number, and every other field is stepped over, so a newer Keynote
//! that adds fields still reads. Snappy and the protobuf wire format are decoded here too (both are small), which
//! keeps the build free of code generators and new crates.
//!
//! A `.key` can come from anyone and this runs on the presentation computer during a service, so the reader treats
//! every byte as hostile: every size is checked before it is allocated, all unpacked data together is capped, the
//! object count is capped, every walk that follows ids keeps a seen-set and a depth limit, text positions are checked
//! against the text, numbers are clamped, and `Data/` names are plain file names. A broken part leaves that part out;
//! nothing panics.
//!
//! Not read yet: tables, charts, movies (marked by their box), strokes, shadows, opacity, shape outlines other than
//! rectangles and lines, picture bullets, animations and transitions, and the Keynote 6 form that keeps its objects
//! in `Index.zip`.
pub mod design;
pub mod model;

mod iwa;
mod proto;
mod read;
mod snappy;
mod style;
mod text;

pub use read::{read, read_path, Media, MAX_SLIDES};

/// Why a Keynote file could not be read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReadError {
    /// Not a zip, or not a Keynote document inside.
    NotKeynote,
    /// The file could not be opened.
    Unreadable,
    /// Made by Keynote 6 (2013-2015), which kept its objects in `Index.zip`.
    TooOld,
    /// It has a password.
    Password,
    /// It unpacks to more than the reader allows.
    TooBig,
}

impl ReadError {
    /// What to tell the operator.
    pub fn message(self) -> String {
        match self {
            ReadError::NotKeynote => crate::tr!("This doesn't look like a Keynote file."),
            ReadError::Unreadable => crate::tr!("This Keynote file could not be opened."),
            ReadError::TooOld => crate::tr!("This Keynote file is from an old Keynote. Open it in Keynote, save it, and import again."),
            ReadError::Password => crate::tr!("This Keynote file has a password. Remove it in Keynote and import again."),
            ReadError::TooBig => crate::tr!("This Keynote file is too big to read."),
        }
    }
}

impl std::fmt::Display for ReadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message())
    }
}
