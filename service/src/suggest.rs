//! What this server asks an AI for, if whoever runs it said which one. It's asked in the same words as the app does it, gets to know as
//! little, and what it says is only ever given to whoever wanted to know. Nothing changes by it.

use crate::error::{Error, Result};
use excalidraw_rs::ai::{self, Access, Question, Said, Service};
use excalidraw_rs::architecture::context::{self, About, Context, Suggestion};
use excalidraw_rs::architecture::{Graph, Id, Model};
use std::collections::BTreeSet;
use tokio::sync::Semaphore;

/// An answer can take minutes, and nobody else should have to wait for that.
const AT_ONCE: usize = 3;

pub struct Assistant {
    access: Access,
    turns: Semaphore,
}

impl std::fmt::Debug for Assistant {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        // it ends up in logs, and the key doesn't
        write!(f, "{} at {}", self.access.model, self.access.address)
    }
}

/// What would be sent, to the letter, and what it's about.
pub struct Asked {
    question: Question,
    context: Context,
    model: Model,
}

impl Asked {
    /// The texts for suggestions about something. Nothing of the domains in `without` is in them.
    pub fn about(m: &Model, about: &About, without: &BTreeSet<Id>) -> Result<Asked> {
        let c = context::context(m, &Graph::new(m), about, without);
        if c.about.is_empty() {
            return Err(Error::Bad("All of it is in domains that are left out.".into()));
        }
        let question = Question { system: context::suggest_system(), said: vec![Said { by_user: true, text: context::suggest_text(&c) }], picture: None };
        Ok(Asked { question, context: c, model: m.clone() })
    }

    pub fn texts(&self) -> Vec<String> {
        std::iter::once(&self.question.system).chain(self.question.said.iter().map(|s| &s.text)).cloned().collect()
    }
}

impl Assistant {
    /// `address` is up to where `/chat/completions` and the like begin, such as `https://ai.example.com/v1`.
    pub fn new(address: &str, model: &str, key: &str) -> std::result::Result<Assistant, String> {
        let address = address.trim().trim_end_matches('/');
        if !address.starts_with("https://") && !ai::is_here(address) {
            return Err(format!("EXCALIPANEL_AI has to begin with https://, or be of this computer, and {address} isn't"));
        }
        let access = Access { service: Service::at(address), address: address.into(), key: key.trim().into(), model: model.trim().into() };
        Ok(Assistant { access, turns: Semaphore::new(AT_ONCE) })
    }

    pub fn at(&self) -> &str {
        &self.access.address
    }

    pub fn model(&self) -> &str {
        &self.access.model
    }

    /// Asks, and gives what can be used of the answer.
    pub fn suggest(&self, a: &Asked) -> Result<Vec<Suggestion>> {
        let _turn = self.turns.try_acquire().map_err(|_| Error::TooMany)?;
        let answer = ai::whole_answer(&self.access, &a.question).map_err(|e| {
            // where it is and what it says is for whoever runs the server
            eprintln!("the AI: {e}");
            Error::Conflict("The AI that this server asks didn't answer. Try again later, or ask whoever runs the server.".into())
        })?;
        let found = context::read_suggestions(&a.model, &a.context, &answer);
        Ok(found.ok_or_else(|| Error::Conflict("The AI's answer can't be used. Try again.".into()))?.0)
    }
}
