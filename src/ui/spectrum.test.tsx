// Tests for the corner sliders' wording and snapping (TRK-4).
import { describe, expect, it, vi } from 'vitest'
import { fireEvent, render, screen } from '@testing-library/react'
import { changeLabel, restrictionLabel } from './describe'
import { snapToMiddle } from './slider-math'
import { SpectrumSlider } from './SpectrumSlider'

const words = { down: 'Decreasing', middle: 'Constant', up: 'Increasing' }

describe('slider wording', () => {
  it('names the chicane restriction from open to tight, medium in the middle (TRK-5)', () => {
    expect(restrictionLabel(0)).toBe('Open')
    expect(restrictionLabel(0.5)).toBe('Medium')
    expect(restrictionLabel(0.75)).toBe('Fairly tight')
    expect(restrictionLabel(1)).toBe('Tight')
  })

  it('names a change slider by side and size', () => {
    expect(changeLabel(0, words)).toBe('Constant')
    expect(changeLabel(-0.3, words)).toBe('Slightly decreasing')
    expect(changeLabel(-1, words)).toBe('Decreasing')
    expect(changeLabel(0.8, words)).toBe('Increasing')
  })
})

describe('SpectrumSlider', () => {
  it('snaps values near the middle to the exact middle', () => {
    expect(snapToMiddle(0.05, -1, 1)).toBe(0)
    expect(snapToMiddle(0.2, -1, 1)).toBe(0.2)
  })

  it('shows its end labels and readout, and reports smooth values', () => {
    const onChange = vi.fn<(v: number) => void>()
    render(<SpectrumSlider label="Radius Change" value={0} onChange={onChange} min={-1} max={1} startLabel="Decreasing" middleLabel="Constant" endLabel="Increasing" readout="Constant" />)
    const slider = screen.getByRole('slider', { name: /radius/i })
    expect(screen.getByText('Decreasing')).toBeInTheDocument()
    fireEvent.change(slider, { target: { value: '0.62' } })
    expect(onChange).toHaveBeenLastCalledWith(0.62)
    fireEvent.change(slider, { target: { value: '0.04' } })
    expect(onChange).toHaveBeenLastCalledWith(0)
  })

  it('shows only the readout when it has no end labels, as the corner Radius slider does (TRK-4)', () => {
    const { container } = render(<SpectrumSlider label="Radius" value={0.5} onChange={vi.fn<(v: number) => void>()} min={0} max={1} readout="21.0 m" />)
    expect(screen.getByRole('slider', { name: /radius/i })).toHaveAttribute('aria-valuetext', '21.0 m')
    expect(container.querySelector('.spectrum-ends')).toBeNull()
  })
})
