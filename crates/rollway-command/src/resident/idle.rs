//! The end of a resident that no service keeps, once it is idle
//! (the-service-manager-starts-each-resident). It ends only where a new event of
//! Rollway's store alone takes a plan further, since the command that writes one starts
//! the next resident. The judgement is [`rollway_rules::rest::may_rest`]; here is what it
//! reads: how each drive stood at its last look, and how many events wait for the cloud.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use rollway_rules::rest::{may_rest, Drive, IDLE_FOR};
use tokio_util::sync::CancellationToken;
use weir_resident::store::DriveId;

use super::drive::{Hosting, EVERY};

/// How each drive that the resident keeps stands, as its own task writes it.
#[derive(Clone, Default)]
pub struct Standings(Arc<Mutex<Kept>>);

#[derive(Default)]
struct Kept {
    /// Whether a `host.toml` of the computer does not read, which can list any drive.
    is_unread: bool,
    drives: BTreeMap<String, Drive>,
}

impl Standings {
    fn kept(&self) -> MutexGuard<'_, Kept> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn files_are_unread(&self, is_unread: bool) {
        self.kept().is_unread = is_unread;
    }

    /// Takes it that `drive` stands as `stands`.
    pub fn stands(&self, drive: &DriveId, stands: Drive) {
        let mut kept = self.kept();
        kept.drives.insert(drive.as_str().to_owned(), stands);
    }

    /// Forgets `drive`, which the resident keeps no more.
    pub fn forgets(&self, drive: &DriveId) {
        self.kept().drives.remove(drive.as_str());
    }

    /// How each drive stands, where `waiting` gives how many events of its store wait
    /// for the cloud, or none where nobody knows.
    fn each(&self, waiting: &BTreeMap<String, Option<usize>>) -> Vec<Drive> {
        let kept = self.kept();
        let files = Drive {
            is_unread: kept.is_unread,
            ..Drive::default()
        };
        let drives = kept.drives.iter().map(|(id, drive)| {
            let waiting = waiting.get(id).copied().unwrap_or_default();
            Drive {
                is_unread: drive.is_unread || waiting.is_none(),
                waiting: waiting.unwrap_or_default(),
                ..*drive
            }
        });
        drives.chain([files]).collect()
    }
}

impl Hosting {
    /// Looks each minute until `quit` whether the resident may end for being idle, and
    /// has it end then. One that a service keeps never does.
    pub async fn ends_once_idle(self, quit: CancellationToken) {
        if self.own.managed {
            return;
        }
        loop {
            tokio::select! {
                biased;
                () = quit.cancelled() => return,
                () = tokio::time::sleep(EVERY) => {}
            }
            let mut waiting = BTreeMap::new();
            for lead in self.leads.each() {
                let waits = lead.waiting().await;
                waiting.insert(lead.drive.as_str().to_owned(), waits);
            }
            let may = |since| may_rest(&self.standings.each(&waiting), since);
            self.own.ending.rests(IDLE_FOR, may);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::future::pending;
    use std::time::Duration;

    use rollway_rules::NewWork;
    use serde_json::json;
    use weir_resident::kit::{self, Kit, Setup};
    use weir_resident::run::Why;

    use super::super::asks::tests::{stores, Talk};
    use super::super::drive::tests::{hosting, of_status, Kept, Runs, FAILED};
    use super::super::ending::{Ending, Own};
    use super::super::tests::lists;
    use super::*;
    use crate::commands::follow::follow;
    use crate::commands::follow::world::{screen, works, Step, World};
    use crate::commands::support::{self, approved, id, no_bolt};
    use crate::commands::Host;
    use crate::store::led;
    use crate::store::open::tests::{attach, ROLLWAYS};

    const A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

    async fn minutes(minutes: u64) {
        tokio::time::sleep(Duration::from_secs(minutes * 60 + 1)).await;
    }

    /// A command's host on the kit's drive `local`, on the flume `world`.
    fn host(kit: &Kit, world: &World) -> Host {
        let mut host = support::host(kit, "");
        host.run = Box::new(world.clone());
        host
    }

    /// The unit `tidy` approved, whose place takes `steps`.
    async fn has_work(kit: &Kit, world: &World, steps: &[Step]) {
        world.goes("chore--tidy", steps);
        let units = [no_bolt(&id(0xc1), "tidy")];
        approved(&host(kit, world), id(0xa1), &[], &units).await;
    }

    /// The parts of a resident on the kit's drives that keeps them until the kit ends.
    async fn keeps(kit: &Kit, runs: &Runs, managed: bool) -> Own {
        let mut hosting = hosting(kit, runs, &Kept::default()).await;
        hosting.own.managed = managed;
        let own = hosting.own.clone();
        serves(kit, hosting);
        own
    }

    fn serves(kit: &Kit, hosting: Hosting) {
        let quit = kit.tasks().token().child_token();
        kit.tasks().spawn(|_| hosting.serves(quit));
    }

    fn idle() -> Option<Why> {
        Some(Why::Idle(IDLE_FOR))
    }

    /// The last unit lands in the resident's run: 10 minutes after that, and no sooner,
    /// the resident ends. One that a service keeps answers after an hour still.
    #[test]
    fn a_plan_that_is_done() {
        for managed in [false, true] {
            kit::run(Setup::default(), move |kit| async move {
                let world = World::default();
                has_work(&kit, &world, &[works(1), Step::Lands(A)]).await;
                lists(&kit, &["local"]);
                let runs = Runs::of(&kit, &world);
                let own = keeps(&kit, &runs, managed).await;
                minutes(9).await;
                assert_eq!(runs.drives(), ["local"]);
                assert_eq!(own.ending.why(), None);
                minutes(4).await;
                assert_eq!(own.ending.why(), if managed { None } else { idle() });
                minutes(60).await;
                assert_eq!(own.ending.why().is_none(), managed);
            });
        }
    }

    /// No drive is listed, and none of those that are has a store: it ends too.
    #[test]
    fn nothing_to_keep() {
        for drives in [&[][..], &["local"]] {
            kit::run(Setup::default(), move |kit| async move {
                lists(&kit, drives);
                let runs = Runs::of(&kit, &World::default());
                let own = keeps(&kit, &runs, false).await;
                minutes(12).await;
                assert_eq!(own.ending.why(), idle());
            });
        }
    }

    /// All that is left is a unit that came back, which waits for a person's retry.
    #[test]
    fn a_plan_that_waits_for_a_retry() {
        kit::run(Setup::default(), |kit| async move {
            let world = World::default();
            has_work(&kit, &world, &[works(1), Step::Drops]).await;
            let (mut quiet, _) = screen(pending());
            let left = follow(&mut host(&kit, &world), None, &mut quiet).await;
            left.unwrap_err();
            lists(&kit, &["local"]);
            let runs = Runs::of(&kit, &world);
            let own = keeps(&kit, &runs, false).await;
            minutes(12).await;
            assert_eq!(runs.drives(), Vec::<String>::new());
            assert_eq!(own.ending.why(), idle());
        });
    }

    /// An agent works at a unit for an hour, in a run of the resident's own and in one
    /// that a yes started, and nobody asks: the resident runs on.
    #[test]
    fn an_agent_at_work_for_an_hour() {
        kit::run(Setup::default(), |kit| async move {
            let world = World::default();
            has_work(&kit, &world, &[works(1), Step::Lands(A)]).await;
            lists(&kit, &["local"]);
            let clock = tokio::runtime::Handle::current();
            let runs = Runs::of(&kit, &world).doing(move |runs, drive| {
                // A minute at a time, so that each look of the resident comes.
                for _ in 0..60 {
                    clock.block_on(async {
                        tokio::time::advance(Duration::from_secs(60)).await;
                        for _ in 0..20 {
                            tokio::task::yield_now().await;
                        }
                    });
                }
                runs.follows(drive)
            });
            let own = keeps(&kit, &runs, false).await;
            minutes(62).await;
            assert_eq!(runs.drives(), ["local"]);
            assert_eq!(own.ending.why(), None);
            minutes(13).await;
            assert_eq!(own.ending.why(), idle());
        });
        kit::run(Setup::default(), |kit| async move {
            let world = World::default();
            has_work(&kit, &world, &[works(1), Step::Lands(A)]).await;
            lists(&kit, &["local"]);
            let folder = host(&kit, &world).store.run().unwrap();
            let _held = folder.take().await.unwrap().unwrap();
            let own = keeps(&kit, &Runs::of(&kit, &world), false).await;
            minutes(60).await;
            assert_eq!(own.ending.why(), None);
        });
    }

    /// Each run dies at once, so a unit waits for the next start: the resident runs on.
    /// So it does while the drive joins a cloud.
    #[test]
    fn a_start_that_waits() {
        for joins in [false, true] {
            kit::run(Setup::default(), move |kit| async move {
                let world = World::default();
                has_work(&kit, &world, &[Step::Lands(A)]).await;
                lists(&kit, &["local"]);
                let dies = |_: &Runs, _: &DriveId| Ok(of_status(FAILED, "no flume"));
                let runs = Runs::of(&kit, &world).doing(dies);
                let runs = runs.asking(Arc::new(move |_| match joins {
                    true => support::joining(),
                    false => NewWork::Starts,
                }));
                let own = keeps(&kit, &runs, false).await;
                minutes(60).await;
                assert_eq!(runs.drives().is_empty(), joins);
                assert_eq!(own.ending.why(), None);
            });
        }
    }

    /// A caller that hears the news holds the resident for as long as it hears them.
    #[test]
    fn an_open_news() {
        kit::run(Setup::default(), |kit| async move {
            let world = World::default();
            has_work(&kit, &world, &[works(1), Step::Drops]).await;
            let (mut quiet, _) = screen(pending());
            let left = follow(&mut host(&kit, &world), None, &mut quiet).await;
            left.unwrap_err();
            lists(&kit, &["local"]);
            let runs = Runs::of(&kit, &world);
            let own = keeps(&kit, &runs, false).await;
            minutes(1).await;
            let socket = runs.socket.lock().unwrap();
            let socket = socket.as_ref().map(|folder| led::socket(folder.path()));
            let socket = socket.unwrap();
            // A wait for a line would let the paused clock jump past its bound.
            tokio::time::resume();
            let mut hears = Talk::to(&socket).await;
            let news = hears.ask(json!({"ask": "news", "store": "rollway_local"}));
            assert_eq!(news.await, json!({"news": {}}));
            tokio::time::pause();
            minutes(60).await;
            assert_eq!(own.ending.why(), None);
            drop(hears);
            minutes(13).await;
            assert_eq!(own.ending.why(), idle());
        });
    }

    /// An ask at the very moment at which the resident is found idle: one that began
    /// first holds it, and starts its time again, and one that comes after it is not
    /// taken.
    #[test]
    fn an_ask_at_the_moment() {
        kit::run(Setup::default(), |_kit| async move {
            let rests = |ending: &Ending| ending.rests(IDLE_FOR, |since| may_rest(&[], since));
            let ending = Ending::default();
            tokio::time::sleep(IDLE_FOR).await;
            let begun = ending.begins().unwrap();
            rests(&ending);
            assert_eq!(ending.why(), None);
            tokio::time::sleep(IDLE_FOR * 2).await;
            rests(&ending);
            assert_eq!(ending.why(), None, "it is answered still");
            drop(begun);
            rests(&ending);
            assert_eq!(ending.why(), None, "it ended just now");

            tokio::time::sleep(IDLE_FOR).await;
            rests(&ending);
            assert_eq!(ending.why(), idle());
            assert!(ending.begins().is_none());
        });
    }

    /// An event of a drive that an account attaches waits for a cloud that does not
    /// answer: the resident runs on. So it does while a `host.toml` does not read.
    #[test]
    fn an_event_that_waits_for_the_cloud() {
        kit::run(Setup::default(), |kit| async move {
            let d1 = DriveId::new("d1").unwrap();
            let store = stores(&kit)(&d1, &Default::default());
            let command = support::host_of(store, "");
            approved(&command, id(0xa1), &[], &[no_bolt(&id(0xc1), "tidy")]).await;
            attach(&kit.state().join("accounts"), "a", &[("d1", ROLLWAYS)]);
            attach(
                &kit.state().join("config/accounts"),
                "a",
                &[("d1", ROLLWAYS)],
            );
            let runs = Runs::of(&kit, &World::default());
            let hosting = Hosting {
                stores: stores(&kit),
                ..hosting(&kit, &runs, &Kept::default()).await
            };
            let (leads, own) = (hosting.leads.clone(), hosting.own.clone());
            serves(&kit, hosting);
            minutes(60).await;
            let lead = leads.of("rollway_d1").unwrap();
            assert!(lead.waiting().await > Some(0));
            assert_eq!(runs.drives(), Vec::<String>::new());
            assert_eq!(own.ending.why(), None);
        });
        kit::run(Setup::default(), |kit| async move {
            lists(&kit, &["local"]);
            let file = kit.state().join("config/host.toml");
            std::fs::write(file, "drives = ").unwrap();
            let own = keeps(&kit, &Runs::of(&kit, &World::default()), false).await;
            minutes(60).await;
            assert_eq!(own.ending.why(), None);
        });
    }
}
