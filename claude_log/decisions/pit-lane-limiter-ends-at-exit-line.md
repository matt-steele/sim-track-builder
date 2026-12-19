# Pit lane: limiter ends at exit line

- **2026-12-19: Only the limiter zone is PIT road (IS_PITLANE), the rest of the lane is ROAD.** Alternatives: move the lane's end; add a pit extension setting. Why: AC's player limiter follows the IS_PITLANE surface under the car, so the surface must end where the zone does; the Blender stage reads the same mesh names, so one change covers both exports.
