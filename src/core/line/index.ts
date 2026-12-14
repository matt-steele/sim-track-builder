/**
 * Public entry point for racing lines. Import from `@core/line` only (NFR-12).
 *
 * @module core/line
 */
export type * from './contract'
export { MIN_HANDLE_GAP_M } from './handle-edits'
export { widestArcLine } from './generator'
export { AI_POINT_STEP_M, aiLineOf, type AiLine, type AiLinePoint } from './ai-line'
