//! What notred's frontends share: [`client`], the socket client notred and notredctl use,
//! and [`ctl`], the `notredctl` bridge notred-tui talks through (notredctl is the only
//! supported connector, README.md).

pub mod client;
pub mod ctl;
