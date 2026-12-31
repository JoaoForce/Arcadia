import { describe, expect, it } from 'vitest'
import { mount } from '@vue/test-utils'
import { createI18n } from 'vue-i18n'
import pt from '@/i18n/pt-BR.json'
import TitleCompletenessCard from '../TitleCompletenessCard.vue'
import type { TitleCompletenessResponse } from '@/services/api/nzbService'

function sampleCompleteness(): TitleCompletenessResponse {
  return {
    title_group_id: 101,
    is_episodic: true,
    total_loaded_releases: 6,
    covered_episodes: 4,
    expected_episodes: 5,
    completion_percent: 80,
    has_absolute_numbering: true,
    count_source: 'official',
    season_division_note: 'Curadoria Sulmar',
    sibling_seasons: [{ title_group_id: 102, season_number: 2, title: 'Temporada 2' }],
    seasons: [
      {
        season_number: 2,
        name: 'Temporada 2',
        status: 'complete',
        has_season_pack: true,
        covered_count: 2,
        individual_count: 2,
        pack_only_count: 0,
        expected_count: 2,
        hidden_count: 0,
        truncated: false,
        episodes: [
          { episode_number: 1, raw_episode_number: 13, title: 'Retorno', state: 'covered', release_count: 1 },
          { episode_number: 2, raw_episode_number: 14, title: 'Horizonte', state: 'covered', release_count: 1 },
        ],
      },
      {
        season_number: 1,
        name: 'Temporada 1',
        status: 'missing',
        has_season_pack: true,
        covered_count: 2,
        individual_count: 1,
        pack_only_count: 1,
        expected_count: 3,
        hidden_count: 0,
        truncated: false,
        episodes: [
          { episode_number: 1, raw_episode_number: 1, title: 'Início', state: 'covered', release_count: 2 },
          { episode_number: 2, raw_episode_number: 2, title: 'Encontro', state: 'season_pack', release_count: 1 },
          { episode_number: 3, raw_episode_number: 3, title: 'Partida', state: 'missing', release_count: 0 },
        ],
      },
    ],
  }
}

function mountCard(completeness = sampleCompleteness()) {
  return mount(TitleCompletenessCard, {
    props: { completeness },
    global: {
      plugins: [createI18n({ legacy: false, locale: 'pt-BR', messages: { 'pt-BR': pt } })],
      stubs: {
        RouterLink: { props: ['to'], template: '<a :href="to"><slot /></a>' },
      },
    },
  })
}

describe('TitleCompletenessCard', () => {
  it('renders percentage pill, 3-state legend, season rows, and counters', () => {
    const wrapper = mountCard()

    expect(wrapper.text()).toContain('COMPLETUDE DO CATÁLOGO')
    expect(wrapper.text()).toContain('80% completo (4/5)')
    expect(wrapper.text()).toContain('Disponível')
    expect(wrapper.text()).toContain('Só via NZB de temporada completa')
    expect(wrapper.text()).toContain('Faltando')
    expect(wrapper.text()).toContain('2/2')
    expect(wrapper.text()).toContain('2/3')
    expect(wrapper.findAll('.season-row')).toHaveLength(2)
  })

  it('hides complete seasons when "Só incompletas" is checked', async () => {
    const wrapper = mountCard()

    const incompleteCheckbox = wrapper.findAll('input[type="checkbox"]').find((input) =>
      wrapper
        .find(`label[for="${input.attributes('id')}"]`)
        .text()
        .includes('Só incompletas'),
    )
    expect(incompleteCheckbox).toBeDefined()

    await incompleteCheckbox?.setValue(true)

    const rows = wrapper.findAll('.season-row')
    expect(rows).toHaveLength(1)
    expect(rows[0].text()).toContain('T1')
    expect(rows[0].text()).not.toContain('T2')
  })

  it('toggles absolute episode numbering when checkbox is enabled', async () => {
    const wrapper = mountCard()

    const absCheckbox = wrapper.findAll('input[type="checkbox"]').find((input) =>
      wrapper
        .find(`label[for="${input.attributes('id')}"]`)
        .text()
        .includes('Numeração absoluta'),
    )
    expect(absCheckbox).toBeDefined()

    const beforeTexts = wrapper.findAll('.ep-slot-btn').map((b) => b.text())
    expect(beforeTexts).toContain('1')
    expect(beforeTexts).not.toContain('13')

    await absCheckbox?.setValue(true)

    const afterTexts = wrapper.findAll('.ep-slot-btn').map((b) => b.text())
    expect(afterTexts).toContain('13')
    expect(afterTexts).toContain('14')
  })

  it('emits selectEpisode, selectSeasonPack, and requestMissing with accessible aria-labels', async () => {
    const wrapper = mountCard()

    const coveredBtn = wrapper.findAll('.ep-slot-btn.is-covered').find((b) => b.attributes('aria-label')?.includes('S01E01'))
    const packBtn = wrapper.findAll('.ep-slot-btn.is-season_pack').find((b) => b.attributes('aria-label')?.includes('S01E02'))
    const missingBtn = wrapper.findAll('.ep-slot-btn.is-missing').find((b) => b.attributes('aria-label')?.includes('S01E03'))

    expect(coveredBtn?.attributes('aria-label')).toContain('Disponível')
    expect(packBtn?.attributes('aria-label')).toContain('Só via NZB de temporada completa')
    expect(missingBtn?.attributes('aria-label')).toContain('Faltando')

    await coveredBtn?.trigger('click')
    await packBtn?.trigger('click')
    await missingBtn?.trigger('click')

    expect(wrapper.emitted('selectEpisode')).toEqual([[{ season: 1, episode: 1 }]])
    expect(wrapper.emitted('selectSeasonPack')).toEqual([[1]])
    expect(wrapper.emitted('requestMissing')).toEqual([[{ season: 1, episode: 3 }]])
  })
})
