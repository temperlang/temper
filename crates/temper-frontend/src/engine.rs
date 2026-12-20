//! The settle loop's scheduler, apart from what its steps do: work items
//! that each wait on at most one fact, an index from facts to their
//! waiters, and a ready queue in a fixed order.
//!
//! - Items run in order of (phase, source position, creation), so a build's
//!   output and errors don't depend on hash order or timing.
//! - A step that can't go on waits on one fact ([`Engine::wait`]); publishing
//!   that fact ([`Engine::publish`]) makes exactly its waiters ready again.
//!   Facts are only ever added.
//! - When nothing is ready but items still wait, the first waiting item
//!   in run order (phase, then source position, then creation) is forced
//!   ([`Next::Force`]). Every waiting item's wait then can't end: it
//!   waits on a fact that nothing will produce, or on a cycle of waits,
//!   since a step always ends done, ready, or waiting, so with none
//!   ready, no chain of waits reaches an item that can run. Its step must
//!   go on without the fact, usually by making an error node, which may
//!   let others go on. Forcing the first one keeps follow-on errors down
//!   and the result deterministic. The waiting items are kept in order,
//!   so finding it costs no more than taking the first, and forcing many
//!   stays linear (RFC 675, S5).
//! - A step budget stops runaway work ([`Next::OutOfBudget`]).
//!
//! [`Engine::chain`] answers "why is this waiting?", for errors and
//! debugging: the facts and items an item's wait leads through.

use std::cmp::Reverse;
use std::collections::{BTreeSet, BinaryHeap, HashMap, HashSet};
use std::hash::Hash;

/// A work item's id, in order of creation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ItemId(pub u32);

/// What to do next.
#[derive(Debug, PartialEq, Eq)]
pub enum Next<F> {
    /// Run this item's step.
    Run(ItemId),
    /// Run this item's step knowing that the fact it waits on won't come.
    Force(ItemId, F),
    /// Nothing is left to do.
    Settled,
    /// The step budget ran out, with this item next.
    OutOfBudget(ItemId),
}

#[derive(Clone, Copy, Debug)]
struct Item<F> {
    phase: u8,
    pos: u32,
    waiting: Option<F>,
    done: bool,
    /// Whether it's in the ready queue.
    queued: bool,
}

/// The scheduler, for facts of type `F`.
#[derive(Debug)]
pub struct Engine<F> {
    items: Vec<Item<F>>,
    ready: BinaryHeap<Reverse<(u8, u32, ItemId)>>,
    /// The items waiting on a fact, in the order they'd run.
    waiting: BTreeSet<(u8, u32, ItemId)>,
    /// Each fact's waiters, and items that waited on it before, which
    /// publishing skips.
    waiters: HashMap<F, Vec<ItemId>>,
    producers: HashMap<F, ItemId>,
    published: HashSet<F>,
    steps: u64,
    /// Steps that forced an item.
    forced: u64,
    budget: u64,
    /// The steps taken before this round's budget was set.
    round_start: u64,
}

impl<F: Copy + Eq + Hash> Engine<F> {
    pub fn new(budget: u64) -> Engine<F> {
        Engine {
            items: Vec::new(),
            ready: BinaryHeap::new(),
            waiting: BTreeSet::new(),
            waiters: HashMap::new(),
            producers: HashMap::new(),
            published: HashSet::new(),
            steps: 0,
            forced: 0,
            budget,
            round_start: 0,
        }
    }

    /// Adds a ready item. Lower phases run first, then lower positions.
    pub fn add(&mut self, phase: u8, pos: u32) -> ItemId {
        let id = ItemId(self.items.len() as u32);
        self.items.push(Item {
            phase,
            pos,
            waiting: None,
            done: false,
            queued: false,
        });
        self.enqueue(id);
        id
    }

    fn enqueue(&mut self, id: ItemId) {
        let item = &mut self.items[id.0 as usize];
        if !item.queued && !item.done {
            item.queued = true;
            self.ready.push(Reverse((item.phase, item.pos, id)));
        }
    }

    /// Starts a round of a session that grows
    /// ([`crate::settle::Incremental`]) with `budget` steps from now: what
    /// earlier rounds left unused doesn't carry over, so a round runs out
    /// as settling what it adds alone would.
    pub fn start_round(&mut self, budget: u64) {
        self.round_start = self.steps;
        self.budget = self.steps.saturating_add(budget);
    }

    /// Steps run since the round started.
    pub fn round_steps(&self) -> u64 {
        self.steps - self.round_start
    }

    /// Frees the items once every one is done, as after a round of a
    /// session that grows, keeping only the facts published; later
    /// items' ids start again at 0. False, keeping them, if any isn't.
    pub fn forget_done(&mut self) -> bool {
        if self.is_busy() {
            return false;
        }
        self.items = Vec::new();
        self.waiters = HashMap::new();
        self.producers = HashMap::new();
        true
    }

    /// Drops every item not done, as if done, after a round that
    /// stopped partway; facts they'd have produced are left unpublished.
    pub fn abandon(&mut self) {
        for item in &mut self.items {
            item.done = true;
            item.queued = false;
            item.waiting = None;
        }
        self.ready.clear();
        self.waiting.clear();
        self.waiters.clear();
        self.producers.clear();
    }

    /// Steps run so far.
    pub fn steps(&self) -> u64 {
        self.steps
    }

    /// Items forced so far.
    pub fn forced(&self) -> u64 {
        self.forced
    }

    /// The next item to run, if any.
    pub fn next_step(&mut self) -> Next<F> {
        if let Some(Reverse((_, _, id))) = self.ready.pop() {
            self.items[id.0 as usize].queued = false;
            if self.steps >= self.budget {
                return Next::OutOfBudget(id);
            }
            self.steps += 1;
            return Next::Run(id);
        }
        match self.stuck() {
            Some((id, fact)) => {
                if self.steps >= self.budget {
                    return Next::OutOfBudget(id);
                }
                self.steps += 1;
                self.forced += 1;
                self.unwait(id);
                Next::Force(id, fact)
            }
            None => Next::Settled,
        }
    }

    /// The earliest waiting item, once none is ready: its wait can't end,
    /// as its chain of waits reaches a fact nobody will produce, or loops.
    fn stuck(&self) -> Option<(ItemId, F)> {
        let &(_, _, id) = self.waiting.first()?;
        Some((id, self.items[id.0 as usize].waiting?))
    }

    /// The order an item runs in.
    fn key(&self, id: ItemId) -> (u8, u32, ItemId) {
        let item = &self.items[id.0 as usize];
        (item.phase, item.pos, id)
    }

    /// Makes an item wait on a fact, or ready again if it's known already.
    pub fn wait(&mut self, id: ItemId, fact: F) {
        if self.published.contains(&fact) {
            self.enqueue(id);
            return;
        }
        self.items[id.0 as usize].waiting = Some(fact);
        self.waiting.insert(self.key(id));
        self.waiters.entry(fact).or_default().push(id);
    }

    /// Stops an item's wait. It stays among the fact's waiters, which
    /// publishing skips, so forcing many waiters of one fact stays linear.
    fn unwait(&mut self, id: ItemId) {
        if self.items[id.0 as usize].waiting.take().is_some() {
            self.waiting.remove(&self.key(id));
        }
    }

    /// Marks an item finished.
    pub fn done(&mut self, id: ItemId) {
        self.unwait(id);
        self.items[id.0 as usize].done = true;
    }

    /// Makes an item ready to run again, as after a step that did part of
    /// its work.
    pub fn again(&mut self, id: ItemId) {
        self.unwait(id);
        self.enqueue(id);
    }

    /// Records that an item will publish a fact, for finding stuck items and
    /// explaining waits.
    pub fn will_produce(&mut self, fact: F, id: ItemId) {
        self.producers.insert(fact, id);
    }

    /// Adds a fact, making its waiters ready.
    pub fn publish(&mut self, fact: F) {
        if !self.published.insert(fact) {
            return;
        }
        self.producers.remove(&fact);
        for id in self.waiters.remove(&fact).unwrap_or_default() {
            if self.items[id.0 as usize].waiting != Some(fact) {
                continue;
            }
            self.items[id.0 as usize].waiting = None;
            self.waiting.remove(&self.key(id));
            self.enqueue(id);
        }
    }

    pub fn is_published(&self, fact: F) -> bool {
        self.published.contains(&fact)
    }

    /// Why an item waits: each fact in its chain of waits, with the item
    /// that would produce it, if any. Stops at a repeat.
    pub fn chain(&self, id: ItemId) -> Vec<(F, Option<ItemId>)> {
        let mut chain = Vec::new();
        let mut seen = HashSet::new();
        let mut at = id;
        while seen.insert(at) {
            let Some(fact) = self.items[at.0 as usize].waiting else {
                break;
            };
            let producer = self.producers.get(&fact).copied();
            chain.push((fact, producer));
            match producer {
                Some(p) => at = p,
                None => break,
            }
        }
        chain
    }

    /// The fact an item waits on.
    pub fn waiting(&self, id: ItemId) -> Option<F> {
        self.items[id.0 as usize].waiting
    }

    /// Whether any item is unfinished.
    pub fn is_busy(&self) -> bool {
        self.items.iter().any(|item| !item.done)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Runs items that each wait on facts in turn, as listed, publishing
    /// their own fact when done; forced items give up their wait. Returns
    /// the order of events.
    fn simulate(plan: &[(u8, u32, &[u32], Option<u32>)], budget: u64) -> Vec<String> {
        let mut engine = Engine::new(budget);
        let mut progress = vec![0; plan.len()];
        for (i, &(phase, pos, _, produces)) in plan.iter().enumerate() {
            let id = engine.add(phase, pos);
            if let Some(fact) = produces {
                engine.will_produce(fact, id);
            }
            assert_eq!(id, ItemId(i as u32));
        }
        let mut log = Vec::new();
        loop {
            let (id, forced) = match engine.next_step() {
                Next::Run(id) => (id, false),
                Next::Force(id, fact) => {
                    log.push(format!("force {} on {fact}", id.0));
                    (id, true)
                }
                Next::Settled => break,
                Next::OutOfBudget(id) => {
                    log.push(format!("budget at {}", id.0));
                    break;
                }
            };
            let i = id.0 as usize;
            let (_, _, waits, produces) = plan[i];
            if forced {
                progress[i] += 1;
            }
            if let Some(&fact) = waits.get(progress[i]) {
                if !engine.is_published(fact) {
                    log.push(format!("{i} waits on {fact}"));
                    engine.wait(id, fact);
                    continue;
                }
                progress[i] += 1;
                engine.again(id);
                continue;
            }
            log.push(format!("{i} done"));
            engine.done(id);
            if let Some(fact) = produces {
                engine.publish(fact);
            }
        }
        log
    }

    #[test]
    fn runs_in_phase_and_position_order() {
        let log = simulate(
            &[(1, 0, &[], None), (0, 9, &[], None), (0, 3, &[], None)],
            100,
        );
        assert_eq!(log, ["2 done", "1 done", "0 done"]);
    }

    #[test]
    fn publishing_wakes_exactly_the_waiters() {
        let log = simulate(
            &[(0, 0, &[7], None), (0, 1, &[8], None), (0, 2, &[], Some(7))],
            100,
        );
        assert_eq!(
            log,
            [
                "0 waits on 7",
                "1 waits on 8",
                "2 done",
                "0 done",
                "force 1 on 8",
                "1 done"
            ]
        );
    }

    #[test]
    fn cycles_break_at_the_earliest_item() {
        // 0 waits on 1's fact, 1 on 2's, 2 on 0's.
        let plan: &[(u8, u32, &[u32], Option<u32>)] = &[
            (0, 5, &[11], Some(10)),
            (0, 1, &[12], Some(11)),
            (0, 3, &[10], Some(12)),
        ];
        let log = simulate(plan, 100);
        assert_eq!(
            log,
            [
                "1 waits on 12",
                "2 waits on 10",
                "0 waits on 11",
                "force 1 on 12",
                "1 done",
                "0 done",
                "2 done"
            ]
        );
    }

    #[test]
    fn chains_explain_waits() {
        let mut engine: Engine<u32> = Engine::new(100);
        let a = engine.add(0, 0);
        let b = engine.add(0, 1);
        engine.will_produce(1, b);
        engine.wait(a, 1);
        engine.wait(b, 2);
        assert_eq!(engine.chain(a), [(1, Some(b)), (2, None)]);
    }

    #[test]
    fn budget_stops_work() {
        let log = simulate(&[(0, 0, &[], None), (0, 1, &[], None)], 1);
        assert_eq!(log, ["0 done", "budget at 1"]);
    }

    /// A round's budget counts from its start: what an earlier round
    /// left unused doesn't carry over.
    #[test]
    fn rounds_budget_from_their_start() {
        let mut engine: Engine<u32> = Engine::new(100);
        let a = engine.add(0, 0);
        assert_eq!(engine.next_step(), Next::Run(a));
        engine.done(a);
        engine.start_round(1);
        let (b, c) = (engine.add(0, 1), engine.add(0, 2));
        assert_eq!(engine.next_step(), Next::Run(b));
        engine.done(b);
        assert_eq!(engine.next_step(), Next::OutOfBudget(c));
        assert_eq!(engine.round_steps(), 1);
    }

    /// Done items are freed only once none is left, keeping the facts
    /// published, and later ids start again at 0.
    #[test]
    fn forget_done_keeps_facts() {
        let mut engine: Engine<u32> = Engine::new(100);
        let a = engine.add(0, 0);
        assert!(!engine.forget_done());
        assert_eq!(engine.next_step(), Next::Run(a));
        engine.done(a);
        engine.publish(7);
        assert!(engine.forget_done());
        let b = engine.add(0, 1);
        assert_eq!(b, ItemId(0));
        assert_eq!(engine.next_step(), Next::Run(b));
        engine.wait(b, 7);
        assert_eq!(engine.next_step(), Next::Run(b));
        engine.done(b);
        assert_eq!(engine.next_step(), Next::Settled);
    }

    /// A forced item that waits on the same fact again is among its
    /// waiters twice, but runs once when it's published.
    #[test]
    fn forced_twice_runs_once() {
        let mut engine: Engine<u32> = Engine::new(100);
        let a = engine.add(0, 0);
        assert_eq!(engine.next_step(), Next::Run(a));
        engine.wait(a, 7);
        assert_eq!(engine.next_step(), Next::Force(a, 7));
        engine.wait(a, 7);
        engine.publish(7);
        assert_eq!(engine.next_step(), Next::Run(a));
        engine.done(a);
        assert_eq!(engine.next_step(), Next::Settled);
    }
}
