//! `fs-modules-planning`: the planning module as a service — one process per person, the contract `tasks.capnp` (`Items` for the
//! cards, `Boards` for the columns) on a Unix socket through fs-rpc, over the store of `fs-tasks-core`.
//!
//! The actor of a request is the user of the connection (fs-rpc reads it from the system), never a field of a message. Storage
//! stays behind the `TaskItems` and `Boards` traits of the core: nothing here knows which store holds the tasks. The command
//! catalog (command id to contract call) is the data file `catalog/commands.json` of this repository, read by the client.
//!
//! The library takes NOTHING from its process: the composition root (the binary of this crate, or a program that links the module
//! in through [`maker()`], feature `maker`) hands it one start value, and [`build`] makes the module of it. Asking the module `person` for the
//! owner is the work of the binary (`main.rs`, feature `service`), started through the shell (`start.rs`: [`PlanningModule`]).
//!
//! Interface status: draft (ADR 0045). Windows: the transport is fs-rpc's named pipe; the tests are written to run there too.
//!
//! Pattern: Facade — this file only declares modules and re-exports.

#![deny(missing_docs)]
#![warn(clippy::pedantic)]
// The generated `Server` traits are async for every method, also those that never wait.
#![allow(clippy::missing_errors_doc, clippy::unused_async_trait_impl)]

mod args;
mod backing;
mod bars;
mod board_cmds;
mod board_rows;
mod boards;
mod build;
mod cards;
mod catalog_file;
mod changes;
mod commands;
mod core;
mod core_conv;
mod core_write;
mod declared;
mod describe;
mod door;
#[cfg(test)]
mod door_tests;
mod edit;
mod errors;
mod facts;
mod feed;
mod forms;
mod items;
mod lane_cmds;
mod lane_cost_cmds;
mod lane_delete_cmd;
mod lane_order_cmds;
mod lane_rows;
mod lanes;
mod list;
#[cfg(feature = "maker")]
mod maker;
mod page_data;
mod place;
#[cfg(test)]
mod place_tests;
mod projection;
mod root;
mod rules;
mod sample;
#[cfg(test)]
mod sample_tests;
mod scope;
#[cfg(test)]
mod scope_tests;
#[cfg(feature = "service")]
mod start;
mod task_cmds;
mod wire;
mod write;
#[cfg(test)]
mod write_tests;
mod zone;

pub use board_cmds::{BOARD_CREATE_ARGS, BOARD_RENAME_ARGS};
pub use build::{build, build_over, open};
pub use catalog_file::{read_type_catalog, type_catalog_bytes, type_registry};
pub use core::PlanningCore;
pub use describe::{PROGRESS, TASK, TaskType};
pub use edit::EDIT_ARGS;
pub use forms::{FORM_BARS, FORM_CARDS, FORM_NAME, FORM_ROWS, LEVEL, PROVIDER};
pub use lane_cmds::{LANE_CLEAR_COLOR_ARGS, LANE_SET_COLOR_ARGS};
pub use lane_cost_cmds::{LANE_CLEAR_MEASURE_ARGS, LANE_SET_MEASURE_ARGS};
pub use lane_delete_cmd::LANE_DELETE_ARGS;
pub use lane_order_cmds::{LANE_ADD_ARGS, LANE_MOVE_ARGS};
#[cfg(feature = "maker")]
pub use maker::{PlanningMaker, maker};
pub use root::{CAPABILITIES, CONTRACT_VERSION, Planning, actor_of};
pub use rules::PlanningRules;
pub use sample::{READ_ONLY, SAMPLE_PROGRAM, sample_repo, socket_program};
#[cfg(feature = "service")]
pub use start::PlanningModule;
pub use write::{CREATE_ARGS, MOVE_ARGS};
pub use zone::computer_zone;

/// The name of the module for the socket (`$XDG_RUNTIME_DIR/freesynergy/planning.sock`) and the data folder: the one constant of the client.
pub const PROGRAM: &str = fs_module_planning_client::SOCKET_PROGRAM;
