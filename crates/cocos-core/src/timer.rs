use crate::models::Tempo;

/// Current phase of a guided movement or stretch timer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimerPhase {
    Idle,
    Prep,
    Eccentric,
    Hold,
    Concentric,
    Rest,
    Completed,
}

/// Output emitted after advancing the timer by `dt_secs`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TimerTick {
    pub phase_changed: bool,
    pub rep_completed: bool,
    pub set_completed: bool,
    pub session_completed: bool,
}

/// Deterministic tempo & rep/hold state machine for guided sessions.
#[derive(Debug, Clone)]
pub struct TimerState {
    pub phase: TimerPhase,
    pub current_set: u16,
    pub total_sets: u16,
    pub current_rep: u16,
    pub total_reps: u16,
    pub phase_remaining_secs: f32,
    pub tempo: Tempo,
    pub rest_secs: u16,
    pub paused: bool,
}

impl TimerState {
    pub fn new(total_sets: u16, total_reps: u16, tempo: Tempo, rest_secs: u16) -> Self {
        Self {
            phase: TimerPhase::Idle,
            current_set: 1,
            total_sets: total_sets.max(1),
            current_rep: 1,
            total_reps: total_reps.max(1),
            phase_remaining_secs: 0.0,
            tempo,
            rest_secs,
            paused: false,
        }
    }

    pub fn start(&mut self) {
        self.current_set = 1;
        self.current_rep = 1;
        self.paused = false;
        self.phase = TimerPhase::Prep;
        self.phase_remaining_secs = 3.0;
    }

    pub fn toggle_pause(&mut self) {
        if self.phase != TimerPhase::Idle && self.phase != TimerPhase::Completed {
            self.paused = !self.paused;
        }
    }

    /// Advances the timer by `dt_secs` and reports phase/rep/set transitions.
    pub fn tick(&mut self, dt_secs: f32) -> TimerTick {
        let mut tick = TimerTick {
            phase_changed: false,
            rep_completed: false,
            set_completed: false,
            session_completed: false,
        };

        if self.paused
            || self.phase == TimerPhase::Idle
            || self.phase == TimerPhase::Completed
            || dt_secs <= 0.0
        {
            return tick;
        }

        self.phase_remaining_secs -= dt_secs;
        while self.phase_remaining_secs <= 0.0 && self.phase != TimerPhase::Completed {
            let overflow = -self.phase_remaining_secs;
            self.advance_phase(&mut tick);
            if self.phase != TimerPhase::Completed {
                self.phase_remaining_secs -= overflow;
            }
        }

        tick
    }

    fn advance_phase(&mut self, tick: &mut TimerTick) {
        tick.phase_changed = true;
        match self.phase {
            TimerPhase::Prep => self.enter_eccentric_or_hold(),
            TimerPhase::Eccentric => {
                if self.tempo.hold_secs > 0 {
                    self.phase = TimerPhase::Hold;
                    self.phase_remaining_secs = f32::from(self.tempo.hold_secs);
                } else {
                    self.enter_concentric_or_next_rep(tick);
                }
            }
            TimerPhase::Hold => self.enter_concentric_or_next_rep(tick),
            TimerPhase::Concentric => self.complete_rep(tick),
            TimerPhase::Rest => {
                self.current_set += 1;
                self.current_rep = 1;
                self.enter_eccentric_or_hold();
            }
            TimerPhase::Idle | TimerPhase::Completed => {}
        }
    }

    fn enter_eccentric_or_hold(&mut self) {
        if self.tempo.eccentric_secs > 0 {
            self.phase = TimerPhase::Eccentric;
            self.phase_remaining_secs = f32::from(self.tempo.eccentric_secs);
        } else if self.tempo.hold_secs > 0 {
            self.phase = TimerPhase::Hold;
            self.phase_remaining_secs = f32::from(self.tempo.hold_secs);
        } else {
            self.phase = TimerPhase::Concentric;
            self.phase_remaining_secs = f32::from(self.tempo.concentric_secs.max(1));
        }
    }

    fn enter_concentric_or_next_rep(&mut self, tick: &mut TimerTick) {
        if self.tempo.concentric_secs > 0 {
            self.phase = TimerPhase::Concentric;
            self.phase_remaining_secs = f32::from(self.tempo.concentric_secs);
        } else {
            self.complete_rep(tick);
        }
    }

    fn complete_rep(&mut self, tick: &mut TimerTick) {
        tick.rep_completed = true;
        if self.current_rep < self.total_reps {
            self.current_rep += 1;
            self.enter_eccentric_or_hold();
        } else {
            tick.set_completed = true;
            if self.current_set < self.total_sets {
                if self.rest_secs > 0 {
                    self.phase = TimerPhase::Rest;
                    self.phase_remaining_secs = f32::from(self.rest_secs);
                } else {
                    self.current_set += 1;
                    self.current_rep = 1;
                    self.enter_eccentric_or_hold();
                }
            } else {
                self.phase = TimerPhase::Completed;
                self.phase_remaining_secs = 0.0;
                tick.session_completed = true;
            }
        }
    }
}
