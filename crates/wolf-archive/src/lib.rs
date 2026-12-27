//! `.wolf` archive reading and the virtual file system (VFS).
//!
//! The VFS layers loose files over archives and resolves paths case-insensitively, accepting both
//! `\` and `/` separators (milestone M2).
