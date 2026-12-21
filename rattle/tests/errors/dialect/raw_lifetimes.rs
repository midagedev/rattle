// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! `r#` is forbidden in a lifetime before the same words as in a name.

fn of_lifetimes<'r#self>(x: &'r#self u8) -> &'r#self u8 {
    x
}
