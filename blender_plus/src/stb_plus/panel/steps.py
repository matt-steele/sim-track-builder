"""A build as named steps, run one at a time, with what each did.

The headless build runs every step in a loop (`run_all`); the Blender panel runs one
step per timer tick (`advance`), so the viewport redraws between steps and the person
watches the scene fill. Both run the same steps in the same order, so the panel's
result is the command line's (FR-29).
"""

from __future__ import annotations

import time
from collections.abc import Callable, Sequence
from dataclasses import dataclass, field
from typing import Generic, TypeVar

S = TypeVar("S")
"""The state the steps share (the Blender layer's build state)."""

WAITING, RUNNING, DONE, SKIPPED, FAILED = "waiting", "running", "done", "skipped", "failed"
"""Step statuses, in the order a step can pass through them."""


@dataclass(frozen=True)
class Step(Generic[S]):
    """One named piece of a build.

    Attributes:
        id: short stable name (`plan`, `scatter`, ...).
        label: what the step does, as the panel shows it.
        run: does the step's work on the shared state.
        stage: the build-choice stage (`build.STAGES`) that leaves this step out, if any.
        background: whether the step touches no Blender data, so the panel may run it
            on a worker thread and keep the window responsive meanwhile.

    """

    id: str
    label: str
    run: Callable[[S], None]
    stage: str | None = None
    background: bool = False


@dataclass
class StepRecord:
    """What happened to one step: its status and how long it took (seconds)."""

    id: str
    label: str
    status: str = WAITING
    seconds: float = 0.0


@dataclass
class StepRunner(Generic[S]):
    """Runs `steps` on `state` one at a time and records each step's outcome.

    Steps whose `stage` is in `skip` are marked skipped and not run. The first step
    that raises stops the run: it is marked failed and the exception kept in `error`.
    """

    steps: Sequence[Step[S]]
    state: S
    skip: frozenset[str] = frozenset()
    clock: Callable[[], float] = time.monotonic
    records: list[StepRecord] = field(init=False)
    error: Exception | None = field(default=None, init=False)
    _next: int = field(default=0, init=False)

    def __post_init__(self) -> None:
        """Starts every step as waiting."""
        self.records = [StepRecord(step.id, step.label) for step in self.steps]

    @property
    def finished(self) -> bool:
        """Whether no step is left to run (all ran, or one failed)."""
        return self.error is not None or self._next >= len(self.steps)

    @property
    def upcoming(self) -> Step[S] | None:
        """The step `advance` runs next (left-out steps passed over), or None when finished."""
        if self.error is not None:
            return None
        ahead = (step for step in self.steps[self._next :] if step.stage not in self.skip)
        return next(ahead, None)

    @property
    def fraction(self) -> float:
        """Share of the steps that are done or skipped, 0 to 1."""
        settled = sum(record.status in (DONE, SKIPPED) for record in self.records)
        return settled / len(self.records) if self.records else 1.0

    def advance(self) -> bool:
        """Runs the next step (skipping left-out ones); returns whether steps remain.

        Never raises: a failing step's exception is kept in `error`.
        """
        # Step 1: steps the choices leave out are passed over without running.
        while not self.finished and self.steps[self._next].stage in self.skip:
            self.records[self._next].status = SKIPPED
            self._next += 1
        if self.finished:
            return False
        # Step 2: run the step, timing it; an exception stops the run here.
        step, record = self.steps[self._next], self.records[self._next]
        record.status = RUNNING
        started = self.clock()
        try:
            step.run(self.state)
        except Exception as error:  # why: the panel shows any failure inline, never crashes
            record.status, self.error = FAILED, error
        else:
            record.status = DONE
            self._next += 1
        record.seconds = self.clock() - started
        return not self.finished

    def run_all(self) -> S:
        """Runs every remaining step; returns the state. Re-raises a step's exception."""
        while self.advance():
            pass
        if self.error is not None:
            raise self.error
        return self.state

    def failure(self) -> str | None:
        """The failed step and why, as one line ("Planning ...: reason"); None if none."""
        if self.error is None:
            return None
        failed = next(record for record in self.records if record.status == FAILED)
        return f"{failed.label}: {self.error}"
