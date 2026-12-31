//! What's known of a proposal besides what's in it, and what's news to those who follow something: that the rules hold, whatever was said and done.

#[path = "support/random.rs"]
mod random;
use excalidraw_rs::architecture::following::{Followed, news, what_counts};
use excalidraw_rs::architecture::review::*;
use excalidraw_rs::architecture::*;
use excalidraw_rs::architecture_ui::example;
use random::{Dice, anything};
use std::collections::BTreeSet;

const PEOPLE: [&str; 5] = ["ann", "ben", "cleo", "dan", "bot"];

fn draft(revision: u64, status: DraftStatus) -> Draft {
    let mut s = Session::new(example());
    s.new_draft("Plan", "");
    Draft { revision, status, ..s.project().drafts[0].clone() }
}

fn any(dice: &mut Dice) -> (Standing, Draft, Rules) {
    let revision = 3 + dice.roll(3) as u64;
    let status = [DraftStatus::InProgress, DraftStatus::InProgress, DraftStatus::InProgress, DraftStatus::Merged, DraftStatus::Archived][dice.roll(5)];
    let reviews = (0..dice.roll(9)).map(|i| {
        let u = PEOPLE[dice.roll(5)];
        let verdict = [Verdict::Approve, Verdict::Approve, Verdict::AskForChanges, Verdict::Comment][dice.roll(4)];
        Review { id: format!("r{i}"), user: u.into(), name: u.into(), program: u == "bot", verdict, revision: 3 + dice.roll(3) as u64, time: i as i64, ..Default::default() }
    }).collect();
    let owners = (0..dice.roll(3)).map(|i| OwnersSay { team: format!("t{i}"), name: format!("Team {i}"), fine: dice.roll(2) == 0 }).collect();
    let makers = PEOPLE[..4].iter().filter(|_| dice.roll(4) == 0).map(|u| Id::from(*u)).collect();
    let asked = vec![Reviewer { user: "ben".into(), ..Default::default() }];
    let s = Standing { draft: "d".into(), reviews, owners, makers, asked, ready: (dice.roll(4) > 0).then_some(1), ..Default::default() };
    (s, draft(revision, status), Rules { only_proposals: dice.roll(3) > 0, approvals: dice.roll(8) as u8, owners: dice.roll(2) == 0 })
}

#[test]
fn whatever_was_said_the_rules_hold() {
    let mut seen = BTreeSet::new();
    for seed in 1..3000u64 {
        let mut dice = Dice(seed * 104_729);
        let (s, d, rules) = any(&mut dice);
        let x = s.clone().settled(&d, &rules);
        let r = rules.tidy();
        assert!(r.approvals <= MOST_APPROVALS && (r.only_proposals || r == Rules::default()));
        seen.insert(format!("{:?} {}", x.state, x.held.is_some()));
        // only people who didn't make it, each once, and only for how it is now
        let last = |u: &str| x.reviews.iter().rev().find(|r| r.user == u && r.revision == d.revision && r.verdict != Verdict::Comment).map(|r| r.verdict);
        let yes = PEOPLE[..4].iter().filter(|u| last(u) == Some(Verdict::Approve) && !x.makers.iter().any(|m| m == *u)).count();
        assert_eq!(x.approvals, yes, "{seed}: {x:?}");
        let asked = PEOPLE.iter().any(|u| last(u) == Some(Verdict::AskForChanges));
        match x.state {
            ProposalState::Approved => assert!(yes >= x.needed.max(1) && !asked && x.ready.is_some() && (!r.owners || x.owners.iter().all(|o| o.fine))),
            ProposalState::ChangesAsked => assert!(asked),
            _ => {}
        }
        // approved is what can go in, wherever something is asked for at all
        if d.status == DraftStatus::InProgress && r.wants_eyes() && x.ready.is_some() {
            let fits = !asked && yes >= usize::from(r.approvals) && (!r.owners || x.owners.iter().all(|o| o.fine));
            assert_eq!(x.held.is_none(), fits, "{seed}: {x:?}");
        }
        assert!(r.only_proposals || x.held.is_none());
        // once it's changed, no approval is left of it
        let later = Draft { revision: d.revision + 9, ..d.clone() };
        let y = s.clone().settled(&later, &rules);
        assert!(y.approvals == 0 && y.reviews.iter().all(|r| !r.counts) && y.asked.iter().all(|a| !a.answered) && !matches!(y.state, ProposalState::Approved | ProposalState::ChangesAsked));
        // and it's the same however often it's worked out
        assert_eq!(x.clone().settled(&d, &rules), x);
    }
    assert!(seen.len() >= 9, "{seen:?}");
}

/// Whatever is done to a model, what's told of it is there, or was, is told once, and is never only about looks.
#[test]
fn news_is_of_what_there_is() {
    for seed in 1..60u64 {
        let mut dice = Dice(seed * 7919);
        let mut m = example().model;
        for n in 0..30 {
            let Some(c) = anything(&m, &mut dice, &format!("n{n}")) else { continue };
            let Ok(next) = tried(&m, &[c], n) else { continue };
            let changes = m.changed_in(&next);
            let all = news(&next, &changes);
            let mut once = BTreeSet::new();
            // of tags and the like it's only told that there was something in the landscape
            for x in all.iter().filter(|x| x.what != Followed::Landscape) {
                assert!(once.insert((format!("{:?}", x.what), x.item.clone())), "{seed}/{n}: twice {x:?}");
                let there = |m: &Model| match x.what {
                    Followed::Object => m.objects.contains_key(&x.item),
                    Followed::Diagram => m.diagrams.contains_key(&x.item),
                    Followed::Decision => m.decisions.contains_key(&x.item),
                    _ => false,
                };
                assert!(there(&m) || there(&next), "{seed}/{n}: {x:?}");
                assert_eq!(x.how == "removed", !there(&next), "{seed}/{n}: {x:?}");
            }
            if changes.iter().all(|c| what_counts(c).is_none()) {
                assert!(all.is_empty(), "{seed}/{n}: {all:?}");
            }
            m = next;
        }
    }
}
