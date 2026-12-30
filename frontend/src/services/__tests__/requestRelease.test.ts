import { expect, it } from 'vitest'
import { parseReleaseId } from '../requestRelease'
import { mergeSettings, visibleSetting } from '../legacy'

const origin = 'https://example.test'
it('accepts local NZB links and safe IDs', () => {
  for (const value of ['59', '/nzb/59', origin + '/nzb/59/?from=catalog']) expect(parseReleaseId(value, origin, false)).toBe(59)
  for (const value of ['0', '-2', '3x', '/torrent/59', '?torrentId=59', 'https://other.test/nzb/59', '9007199254740992'])
    expect(parseReleaseId(value, origin, false)).toBeNull()
})
it('retains hidden permissions while editing request and NZB permissions', () => {
  expect(mergeSettings(['upload_torrent', 'download_nzb'], ['create_torrent_request', 'upload_nzb'])).toEqual([
    'upload_torrent',
    'create_torrent_request',
    'upload_nzb',
  ])
  expect(['required_ratio', 'freeleech_tokens', 'view_foreign_hit_and_runs', 'seeding_size', 'max_snatches_per_day'].some(visibleSetting)).toBe(false)
})
