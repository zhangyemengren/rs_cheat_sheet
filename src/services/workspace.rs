//! Editor state shared across tabs. Jobs outlive the page, never the selected example.
use super::runner;
pub use crate::data::examples::{Example, HELLO, SCRATCH, examples};
use nsh_core::{prelude::*, storage::Storage};
use std::{
    collections::HashMap,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::Instant,
};

impl Example {
    fn key(self) -> String {
        format!("draft:{}", self.title)
    }
    fn load(self) -> String {
        Storage::get_item(&self.key()).unwrap_or_else(|| self.code.to_owned())
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Job {
    Run,
    Format,
}

#[derive(Clone, PartialEq, Default)]
pub struct Report {
    pub success: bool,
    pub stopped: bool,
    pub stdout: String,
    pub stderr: String,
    pub elapsed_ms: Option<u128>,
}

#[derive(Clone, Copy)]
pub struct Workspace {
    pub selected: Signal<Example>,
    pub extra: Signal<Option<Example>>,
    pub source: Signal<String>,
    pub edition: Signal<&'static str>,
    pub mode: Signal<&'static str>,
    pub job: Signal<Option<Job>>,
    pub output: Signal<Option<Report>>,
    pub collapsed: Signal<bool>,
    pub save_failed: Signal<bool>,
    unsaved: Stored<HashMap<&'static str, String>>,
    cancel: Stored<Option<Arc<AtomicBool>>>,
    owner: Owner,
}

impl Workspace {
    pub fn new() -> Self {
        let w = Self {
            selected: signal(HELLO),
            extra: signal(None),
            source: signal(HELLO.load()),
            edition: signal("2024"),
            mode: signal("Debug"),
            job: signal(None),
            output: signal(None),
            collapsed: signal(false),
            save_failed: signal(false),
            unsaved: stored(HashMap::new()),
            cancel: stored(None),
            owner: Owner::current(),
        };
        cleanup(move || w.stop());
        w
    }

    pub fn select(self, example: Example) {
        if self.selected.get_untracked() == example {
            return;
        }
        self.stop();
        self.cancel.replace(None);
        let draft = self
            .unsaved
            .with(|drafts| drafts.get(example.title).cloned());
        batch(|| {
            self.selected.set(example);
            self.save_failed.set(draft.is_some());
            self.source.set(draft.unwrap_or_else(|| example.load()));
            self.job.set(None);
            self.output.set(None);
        });
    }

    pub fn open_example(self, example: Example) {
        if example != SCRATCH && !examples().any(|item| item == example) {
            self.extra.set(Some(example));
        }
        self.select(example);
        self.edition.set("2024");
    }

    pub fn modified(self) -> bool {
        self.source.with(|s| s != self.selected.get().code)
    }

    pub fn edit(self, code: String) {
        if self.source.with_untracked(|s| s == &code) {
            return;
        }
        let example = self.selected.get_untracked();
        let failed = if code == example.code {
            Storage::remove_item(&example.key());
            false
        } else {
            Storage::set_item(example.key(), &code).is_err()
        };
        self.unsaved.with(|drafts| {
            if failed {
                drafts.insert(example.title, code.clone());
            } else {
                drafts.remove(example.title);
            }
        });
        self.save_failed.set(failed);
        self.source.set(code);
    }

    pub fn reset(self) {
        self.edit(self.selected.get_untracked().code.to_owned());
        self.output.set(None);
    }

    pub fn stop(self) {
        if let Some(token) = self.cancel.get() {
            token.store(true, Ordering::Relaxed);
        }
    }

    pub fn start(self, job: Job) {
        if self.job.get_untracked().is_some() {
            return;
        }
        let input = self.source.get_untracked();
        let edition = self.edition.get_untracked();
        let release = self.mode.get_untracked() == "Release";
        let token = Arc::new(AtomicBool::new(false));
        self.cancel.replace(Some(token.clone()));
        self.job.set(Some(job));
        self.output.set(None);
        if job == Job::Run {
            self.collapsed.set(false);
        }

        self.owner.run(|| {
            spawn(async move {
                let started = Instant::now();
                let cancel = token.clone();
                let task = blocking(move || match job {
                    Job::Format => runner::format(&input, edition)
                        .map(|code| Outcome::Formatted { input, code }),
                    Job::Run => {
                        runner::execute(&input, edition, release, &cancel).map(Outcome::Ran)
                    }
                })
                .await
                .unwrap_or_else(|e| Err(e.to_string()));

                // A later selection may already have started another compilation.
                if !self
                    .cancel
                    .with(|active| active.as_ref().is_some_and(|v| Arc::ptr_eq(v, &token)))
                {
                    return;
                }
                self.cancel.replace(None);
                self.job.set(None);
                let report = match task {
                    Ok(Outcome::Formatted { input, code }) => {
                        if self.source.with_untracked(|s| s == &input) {
                            self.edit(code);
                        }
                        return;
                    }
                    Ok(Outcome::Ran(output)) => Report {
                        success: output.success,
                        stdout: output.stdout,
                        stderr: output.stderr,
                        elapsed_ms: Some(started.elapsed().as_millis()),
                        ..Report::default()
                    },
                    Err(stderr) => Report {
                        stderr,
                        stopped: token.load(Ordering::Relaxed),
                        ..Report::default()
                    },
                };
                self.collapsed.set(false);
                self.output.set(Some(report));
            });
        });
    }
}

enum Outcome {
    Ran(runner::Output),
    Formatted { input: String, code: String },
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn featured_examples_have_distinct_drafts() {
        let keys: std::collections::HashSet<_> =
            examples().chain([SCRATCH]).map(Example::key).collect();
        assert_eq!(keys.len(), 10);
        assert!(keys.contains("draft:Hello, Rust!"));
        assert!(keys.contains("draft:自由练习"));
    }
}
