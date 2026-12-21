// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! `r#` is forbidden only before `_`, `crate`, `self`, `Self` and `super`. `raw_lifetimes.rs` has the lifetimes.

fn of_self() {
    let r#self = 1;
}

fn of_crate() {
    let r#crate = 1;
}

fn of_super() {
    let r#super = 1;
}

fn of_self_type() {
    let r#Self = 1;
}

fn of_underscore() {
    let r#_ = 1;
}
