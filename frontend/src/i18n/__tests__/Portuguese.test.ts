import { expect, it } from 'vitest'
import en from '../en.json'
import pt from '../pt-BR.json'

function messages(source: object, prefix = '', result = new Map<string, string>()) {
  for (const [key, value] of Object.entries(source)) {
    const path = prefix + key
    if (typeof value === 'string') result.set(path, value)
    else messages(value, path + '.', result)
  }
  return result
}
const parameters = (value: string) => [...new Set(value.match(/{\w+}/g))].sort()
it('covers all English keys in Portuguese, including dynamic labels and their arguments', () => {
  const translations = messages(pt)
  for (const [key, original] of messages(en)) {
    const translated = translations.get(key)?.trim() ?? ''
    expect(translated, key).not.toBe('')
    expect(parameters(translated), key).toEqual(parameters(original))
  }
})
