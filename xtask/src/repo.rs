//! The tasks of this repository. Each CI step runs one of them.

use crate::{SELF_CHECK, Step, Task};

/// The tasks, in the order of `cargo xtask list`.
pub const TASKS: &[Task] = &[
    Task {
        name: "fmt",
        about: "Check the format of each crate.",
        steps: &[Step::Cargo(&["fmt", "--all", "--", "--check"])],
    },
    Task {
        name: "clippy",
        about: "Lint each target with warnings denied.",
        steps: &[Step::Cargo(&[
            "clippy",
            "--locked",
            "--all-targets",
            "--",
            "-D",
            "warnings",
        ])],
    },
    Task {
        name: "self-check",
        about: "Lint and test the xtask crate: the task table and the CI guards.",
        steps: SELF_CHECK,
    },
    Task {
        name: "test",
        about: "Run each test. `cargo test` runs the doc tests too, so the README snippets compile.",
        steps: &[Step::Cargo(&["test", "--locked"])],
    },
    Task {
        name: "doc",
        about: "Build the API docs with warnings denied.",
        steps: &[Step::CargoEnv(
            &[("RUSTDOCFLAGS", "-D warnings")],
            &["doc", "--locked", "--no-deps"],
        )],
    },
    Task {
        name: "msrv",
        about: "Check each target on the MSRV toolchain (1.97).",
        steps: &[Step::Toolchain(
            "1.97",
            &["check", "--locked", "--all-targets"],
        )],
    },
];

/// The tasks of `cargo xtask ci`, in the order of the CI jobs.
pub const CI: &[&str] = &["fmt", "clippy", "self-check", "test", "doc", "msrv"];

/// The tasks that only run locally. CI does not run them.
pub const LOCAL: &[&str] = &[];
