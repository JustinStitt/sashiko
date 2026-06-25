pub mod metrics;
// Copyright 2026 The Sashiko Authors
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     https://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

pub mod ai;
pub mod api;
pub mod baseline;
pub mod db;
pub mod email_policy;
pub mod email_router;
pub mod events;
pub mod fetcher;
pub mod git_ops;
pub mod ingestor;
pub mod inspector;
pub mod nntp;
pub mod patch;
pub mod patchwork;
pub mod reviewer;
pub mod settings;
pub mod utils;
pub mod worker;

use std::fmt;
use std::str::FromStr;

/// Represents the current status of a patchset review.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReviewStatus {
    /// The patchset is not yet fully received (e.g., waiting for more parts).
    Incomplete,
    /// The patchset is complete and waiting for review.
    Pending,
    /// The patchset is currently under AI review.
    InReview,
    /// The review process was cancelled.
    Cancelled,
    /// The review was skipped (e.g., due to configuration or filtering).
    Skipped,
    /// The review process completed successfully.
    Reviewed,
    /// The review process failed due to an error.
    Failed,
    /// The patchset failed to apply to the baseline.
    FailedToApply,
}

impl fmt::Display for ReviewStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ReviewStatus::Incomplete => write!(f, "Incomplete"),
            ReviewStatus::Pending => write!(f, "Pending"),
            ReviewStatus::InReview => write!(f, "In Review"),
            ReviewStatus::Cancelled => write!(f, "Cancelled"),
            ReviewStatus::Skipped => write!(f, "Skipped"),
            ReviewStatus::Reviewed => write!(f, "Reviewed"),
            ReviewStatus::Failed => write!(f, "Failed"),
            ReviewStatus::FailedToApply => write!(f, "Failed To Apply"),
        }
    }
}

impl FromStr for ReviewStatus {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "Incomplete" => Ok(ReviewStatus::Incomplete),
            "Pending" => Ok(ReviewStatus::Pending),
            "In Review" => Ok(ReviewStatus::InReview),
            "Cancelled" => Ok(ReviewStatus::Cancelled),
            "Skipped" => Ok(ReviewStatus::Skipped),
            "Reviewed" => Ok(ReviewStatus::Reviewed),
            "Failed" => Ok(ReviewStatus::Failed),
            "Failed To Apply" => Ok(ReviewStatus::FailedToApply),
            _ => Err(()),
        }
    }
}

impl ReviewStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            ReviewStatus::Incomplete => "Incomplete",
            ReviewStatus::Pending => "Pending",
            ReviewStatus::InReview => "In Review",
            ReviewStatus::Cancelled => "Cancelled",
            ReviewStatus::Skipped => "Skipped",
            ReviewStatus::Reviewed => "Reviewed",
            ReviewStatus::Failed => "Failed",
            ReviewStatus::FailedToApply => "Failed To Apply",
        }
    }
}

/// Represents the formatting and validation style for the review report.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize, clap::ValueEnum,
)]
#[serde(rename_all = "lowercase")]
pub enum OutputStyle {
    Lkml,
    Md,
}

impl fmt::Display for OutputStyle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            OutputStyle::Lkml => write!(f, "lkml"),
            OutputStyle::Md => write!(f, "md"),
        }
    }
}

impl FromStr for OutputStyle {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "lkml" => Ok(OutputStyle::Lkml),
            "md" => Ok(OutputStyle::Md),
            _ => Err(format!("Invalid output style: {}", s)),
        }
    }
}

pub mod logging;

/// Information about a review stage.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct StageInfo {
    pub number: u8,
    pub name: &'static str,
    pub description: &'static str,
    pub is_analysis: bool,
}

/// Static list of all available stages in Sashiko.
pub static STAGES: &[StageInfo] = &[
    StageInfo {
        number: 1,
        name: "Analyze commit main goal",
        description: "Evaluate high-level intent, architectural flaws, UAPI breakages, and conceptual correctness.",
        is_analysis: true,
    },
    StageInfo {
        number: 2,
        name: "High-level implementation verification",
        description: "Verify if code matches commit claims, check for interface omissions and semantic correctness.",
        is_analysis: true,
    },
    StageInfo {
        number: 3,
        name: "Execution flow verification",
        description: "Trace control flow, logic errors, incorrect loop conditions, unhandled error paths, and NULL pointer dereferences.",
        is_analysis: true,
    },
    StageInfo {
        number: 4,
        name: "Resource management",
        description: "Check for memory leaks, Use-After-Free, double frees, uninitialized variables, and lifecycle symmetry.",
        is_analysis: true,
    },
    StageInfo {
        number: 5,
        name: "Locking and synchronization",
        description: "Audit concurrency, deadlocks, race conditions, sleeping in atomic context, and RCU rules.",
        is_analysis: true,
    },
    StageInfo {
        number: 6,
        name: "Security audit",
        description: "Scan for buffer overflows, privilege escalations, TOCTOU races, and information leaks.",
        is_analysis: true,
    },
    StageInfo {
        number: 7,
        name: "Hardware engineer's review",
        description: "Rigorously review register accesses, IRQ handling, DMA, timing/delays, and physical state constraints.",
        is_analysis: true,
    },
    StageInfo {
        number: 8,
        name: "Deduplication and Consolidation",
        description: "Consolidate and deduplicate identical or overlapping concerns from previous stages.",
        is_analysis: false,
    },
    StageInfo {
        number: 9,
        name: "Conflict resolution",
        description: "Reconcile concerns with dismissed concerns, verifying claims against the actual code.",
        is_analysis: false,
    },
    StageInfo {
        number: 10,
        name: "Verification and severity estimation",
        description: "Validate concerns into findings, estimate severity, and filter out historical/resolved issues.",
        is_analysis: false,
    },
    StageInfo {
        number: 11,
        name: "Report generation",
        description: "Format the final findings into a polite, standard, inline-commented LKML email reply or Markdown PR comment.",
        is_analysis: false,
    },
];
