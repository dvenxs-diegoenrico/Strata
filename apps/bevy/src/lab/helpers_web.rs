//! Who lives the repeats of an experiment beside the game in a browser: web workers. Each one
//! loads `taller.js`, which holds the simulation alone (`apps/lab-worker`), takes an island as a
//! list of numbers and answers with its reading.
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;

use strata_sim::campaign::Difficulty;
use strata_sim::lab::trial::{rule_bits, Reading};
use web_sys::js_sys::{Array, Number};
use web_sys::wasm_bindgen::closure::Closure;
use web_sys::wasm_bindgen::{JsCast, JsValue};
use web_sys::{MessageEvent, Worker};

use super::run::{Job, Shared};

const SCRIPT: &str = "./taller.js";
/// Safari on an iPad tells of four or eight cores; the picture and the table need one each.
const MOST: usize = 4;

struct Helper {
    worker: Worker,
    // The browser calls these for as long as the worker lives.
    _answer: Closure<dyn FnMut(MessageEvent)>,
    _failure: Closure<dyn FnMut(JsValue)>,
}

thread_local! {
    static HELPERS: RefCell<Vec<Helper>> = const { RefCell::new(Vec::new()) };
}

pub(super) fn start(shared: &Arc<Shared>) -> bool {
    stop();
    let cores = web_sys::window().map_or(2.0, |window| window.navigator().hardware_concurrency());
    let helpers: Vec<Helper> = (0..(cores as usize).saturating_sub(2).clamp(1, MOST))
        .filter_map(|_| helper(shared))
        .collect();
    let any = !helpers.is_empty();
    HELPERS.with(|all| *all.borrow_mut() = helpers);
    any
}

pub(super) fn stop() {
    // Taken out first: ending a worker must not find the list in use.
    let helpers = HELPERS.with(|all| std::mem::take(&mut *all.borrow_mut()));
    for helper in helpers {
        helper.worker.set_onmessage(None);
        helper.worker.set_onerror(None);
        helper.worker.terminate();
    }
}

fn helper(shared: &Arc<Shared>) -> Option<Helper> {
    let worker = Worker::new(SCRIPT).ok()?;
    let job: Rc<Cell<Option<Job>>> = Rc::default();
    let answer = {
        let (shared, worker, job) = (Arc::clone(shared), worker.clone(), Rc::clone(&job));
        Closure::<dyn FnMut(MessageEvent)>::new(move |event: MessageEvent| {
            let done = job.take();
            match (done, reading(&event.data())) {
                (Some(done), Some(reading)) => {
                    shared.finish(done, reading);
                    job.set(send(&shared, &worker));
                }
                (unfinished, _) => shared.give_back(unfinished),
            }
        })
    };
    let failure = {
        let (shared, job) = (Arc::clone(shared), Rc::clone(&job));
        Closure::<dyn FnMut(JsValue)>::new(move |_| shared.give_back(job.take()))
    };
    worker.set_onmessage(Some(answer.as_ref().unchecked_ref()));
    worker.set_onerror(Some(failure.as_ref().unchecked_ref()));
    job.set(send(shared, &worker));
    Some(Helper {
        worker,
        _answer: answer,
        _failure: failure,
    })
}

fn send(shared: &Shared, worker: &Worker) -> Option<Job> {
    let job = shared.next()?;
    let trial = job.1;
    let bits = rule_bits(&trial.options);
    let message: Array = [
        trial.seed,
        trial.dice,
        trial.years,
        u32::from(trial.difficulty == Difficulty::Historical),
        bits as u32,
        (bits >> 32) as u32,
        (bits >> 64) as u32,
        (bits >> 96) as u32,
    ]
    .into_iter()
    .map(JsValue::from)
    .collect();
    if worker.post_message(&message).is_err() {
        shared.give_back(Some(job));
        return None;
    }
    Some(job)
}

/// The worker's answer: one number for each measure, or nothing when it failed.
fn reading(data: &JsValue) -> Option<Reading> {
    let numbers = data.dyn_ref::<Array>()?;
    let mut reading = Reading::default();
    if numbers.length() as usize != reading.0.len() {
        return None;
    }
    for (slot, number) in reading.0.iter_mut().zip(numbers.iter()) {
        *slot = number.dyn_ref::<Number>()?.value_of() as u64;
    }
    Some(reading)
}
