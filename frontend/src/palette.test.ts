import { expect, it } from 'vitest'
import { charcoal, primary } from './palette'
import Aura from '@primeuix/themes/aura'

function luminance(hex: string) {
  const linear = (index: number) => {
    const c = parseInt(hex.slice(index, index + 2), 16) / 255
    return c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4
  }
  return 0.2126 * linear(1) + 0.7152 * linear(3) + 0.0722 * linear(5)
}
function contrast(a: string, b: string) {
  const x = luminance(a),
    y = luminance(b)
  return (Math.max(x, y) + 0.05) / (Math.min(x, y) + 0.05)
}

it('keeps dark theme text, links and actions readable across panels, canvas and hover', () => {
  for (const bg of [charcoal[950], charcoal[900], charcoal[800], charcoal[700]]) {
    for (const fg of [charcoal[50], charcoal[400], primary[400], String(Aura.primitive?.purple?.[300])]) {
      expect(contrast(fg, bg)).toBeGreaterThanOrEqual(4.5)
    }
  }
})
it('keeps light actions readable on white and dark form boundaries visible', () => {
  expect(contrast(primary[700], charcoal[0])).toBeGreaterThanOrEqual(4.5)
  expect(contrast(charcoal[500], charcoal[800])).toBeGreaterThanOrEqual(3)
})
