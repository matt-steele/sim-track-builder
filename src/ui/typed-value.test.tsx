// Typing an exact value into a slider's readout (Matt, Dec 14).
import { fireEvent, render, screen } from '@testing-library/react'
import { describe, expect, it, vi } from 'vitest'
import { formatTyped, parseTyped } from './slider-math'
import { SliderControl } from './SliderControl'

describe('typed slider values', () => {
  it('formats whole numbers plainly and others to two places', () => {
    expect(formatTyped(90)).toBe('90')
    expect(formatTyped(47.5)).toBe('47.5')
    expect(formatTyped(12.3456)).toBe('12.35')
  })

  it('reads numbers with either decimal mark, held within the range', () => {
    expect(parseTyped(' 47,5 ', 0, 270)).toBe(47.5)
    expect(parseTyped('300', 0, 270)).toBe(270)
    expect(parseTyped('-4', 0, 270)).toBe(0)
    expect(parseTyped('abc', 0, 270)).toBeNull()
    expect(parseTyped('', 0, 270)).toBeNull()
  })

  it('opens a field on tap and commits on Enter; Escape keeps the old value', () => {
    const onChange = vi.fn<(value: number) => void>()
    render(<SliderControl label="Degrees" value={90} onChange={onChange} min={0} max={270} step={1} unit="°" typeable />)
    fireEvent.click(screen.getByRole('button', { name: /Degrees: 90 °/ }))
    const field = screen.getByRole('textbox', { name: 'Type degrees' })
    fireEvent.change(field, { target: { value: '87.25' } })
    fireEvent.keyDown(field, { key: 'Enter' })
    expect(onChange).toHaveBeenCalledWith(87.25)
    fireEvent.click(screen.getByRole('button', { name: /Degrees/ }))
    fireEvent.change(screen.getByRole('textbox', { name: 'Type degrees' }), { target: { value: '12' } })
    fireEvent.keyDown(screen.getByRole('textbox', { name: 'Type degrees' }), { key: 'Escape' })
    expect(onChange).toHaveBeenCalledTimes(1)
    expect(screen.queryByRole('textbox')).not.toBeInTheDocument()
  })

  it('steps the slider itself by 1', () => {
    render(<SliderControl label="Degrees" value={90} onChange={() => {}} min={0} max={270} step={1} unit="°" typeable />)
    expect(screen.getByRole('slider')).toHaveAttribute('step', '1')
  })
})
