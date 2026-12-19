# Pit lane: steer shallow pit exit crossing to a Leave angle

- **2026-12-19: Steer by the Leave angle, searched in 1 degree steps by rebuilding the lane.** Alternatives: move blend points automatically (changes the user's drawn shape); auto-apply the Leave angle (silent edit); a closed-form angle (blend curve is not closed form). Why: the Leave angle is the one setting that only turns the crossing, the 0 to 30 degree range is small, and the warning stays advice so nothing is changed behind the user's back.
