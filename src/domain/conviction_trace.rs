//! Trace anonyme gardée d'une entrée du registre : une date et un motif.

use chrono::NaiveDate;

/// Motif de retrait d'une entrée publiée.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WithdrawalReason {
    Rehabilitation,
    Amnesty,
    Annulment,
    Error,
    SourceUnavailable,
    OutOfScope,
}

impl WithdrawalReason {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Rehabilitation => "rehabilitation",
            Self::Amnesty => "amnesty",
            Self::Annulment => "annulment",
            Self::Error => "error",
            Self::SourceUnavailable => "source_unavailable",
            Self::OutOfScope => "out_of_scope",
        }
    }

    pub fn parse(raw: &str) -> Option<Self> {
        [
            Self::Rehabilitation,
            Self::Amnesty,
            Self::Annulment,
            Self::Error,
            Self::SourceUnavailable,
            Self::OutOfScope,
        ]
        .into_iter()
        .find(|reason| reason.as_str() == raw)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConvictionTrace {
    Withdrawn {
        reason: WithdrawalReason,
        on: NaiveDate,
    },
    Corrected {
        on: NaiveDate,
    },
}
