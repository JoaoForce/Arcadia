import { describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { createI18n } from 'vue-i18n'
import pt from '@/i18n/pt-BR.json'
import AnimeCatalogView from '../nzb/AnimeCatalogView.vue'

const mocks = vi.hoisted(() => ({
  gaps: vi.fn(async () => ({ total_incomplete: 49, items: [] })),
  getMalTopAnime: vi.fn(async () => ({
    kind: 'special' as const,
    provider: 'anilist_mal_bridge',
    source_url: 'https://myanimelist.net/topanime.php?type=special',
    cached_at: '2026-12-30T19:00:00Z',
    total_items: 2,
    covered_items: 1,
    items: [
      {
        mal_id: 60022,
        anilist_id: 182469,
        rank: 1,
        title: 'ONE PIECE FAN LETTER',
        title_english: 'One Piece Fan Letter',
        title_japanese: null,
        synonyms: [
          'At once stylish and surreal, this overly long corrupted synopsis paragraph ends with a period and has far more than fourteen words so it must be ignored.',
        ],
        media_type: 'Special',
        episodes: 1,
        score: 8.9,
        year: 2024,
        synopsis: 'Episódio especial comemorativo.',
        cover_url: 'https://cdn.example/op.jpg',
        banner_url: null,
        studios: ['Toei Animation'],
        genres: ['Action'],
        mal_url: 'https://myanimelist.net/anime/60022',
        title_group_id: 11,
        available_nzbs: 2,
        has_dual_audio: true,
        has_ptbr_subs: true,
        top_source: 'Blu-ray',
        top_resolution: '1080p',
      },
      {
        mal_id: 51535,
        anilist_id: 146984,
        rank: 2,
        title: 'Shingeki no Kyojin: Kanketsu-hen',
        title_english: null,
        title_japanese: null,
        synonyms: [
          'At once stylish and surreal, this overly long corrupted synopsis paragraph ends with a period and has far more than fourteen words so it must be ignored.',
        ],
        media_type: 'Special',
        episodes: 2,
        score: 8.87,
        year: 2023,
        synopsis: 'Capítulos finais especiais.',
        cover_url: 'https://cdn.example/aot.jpg',
        banner_url: null,
        studios: ['MAPPA'],
        genres: ['Action'],
        mal_url: 'https://myanimelist.net/anime/51535',
        title_group_id: null,
        available_nzbs: 0,
        has_dual_audio: false,
        has_ptbr_subs: false,
        top_source: null,
        top_resolution: null,
      },
    ],
  })),
  importMalAnime: vi.fn(async () => ({
    title_group_id: 42,
    created: true,
    mal_id: 51535,
    anilist_id: 146984,
    title: 'Shingeki no Kyojin: Kanketsu-hen',
    aliases: ['Attack on Titan: The Final Chapters'],
    media_type: 'Special',
    episodes: 2,
    score: 8.87,
    year: 2023,
    cover_url: 'https://cdn.example/aot.jpg',
    banner_url: null,
    studios: ['MAPPA'],
    mal_url: 'https://myanimelist.net/anime/51535',
  })),
  syncMalCollage: vi.fn(async () => ({
    collage_id: 7,
    collage_name: 'Top Especiais — MyAnimeList',
    kind: 'special',
    total_entries: 2,
    covered_entries: 1,
    imported_titles: 1,
  })),
  push: vi.fn(),
}))

vi.mock('@/stores/user', () => ({
  useUserStore: () => ({ permissions: ['upload_nzb', 'moderate_nzb', 'edit_collage'] }),
}))
vi.mock('@/stores/titleGroup', () => ({
  useTitleGroupStore: () => ({
    id: 0,
    name: '',
    content_type: 'tv_show',
    original_release_date: null,
    original_release_date_only_year_known: false,
    $reset: vi.fn(),
  }),
}))
vi.mock('vue-router', () => ({
  RouterLink: { name: 'RouterLink', props: ['to'], template: '<a :href="to"><slot/></a>' },
  useRoute: () => ({ query: { tab: 'mal' } }),
  useRouter: () => ({ push: mocks.push }),
}))
vi.mock('@/services/api/api', () => ({ default: { get: () => Promise.resolve({ data: { data: [] } }) } }))
vi.mock('@/services/api-schema', () => ({
  ContentType: { Movie: 'movie', TvShow: 'tv_show' },
  OrderByDirection: { Asc: 'asc' },
  TorrentSearchOrderByColumn: { TorrentCreatedAt: 'torrent_created_at' },
  searchTorrents: async () => ({ results: [], total_items: 0, page: 1, page_size: 100 }),
}))
vi.mock('@/services/api/nzbService', () => ({
  deleteAnimeWatchlist: async () => undefined,
  getMalTopAnime: mocks.getMalTopAnime,
  importMalAnime: mocks.importMalAnime,
  listAnimeWatchlist: async () => [],
  listNzbCatalogGaps: mocks.gaps,
  searchNzbReleases: async () => ({ items: [], total: 0, offset: 0, limit: 100 }),
  syncMalCollage: mocks.syncMalCollage,
  upsertAnimeWatchlist: async () => ({}),
}))

describe('AnimeCatalogView MyAnimeList Top Specials', () => {
  it('pages beyond 48 and resets the offset for a new search', async () => {
    const wrapper = mount(AnimeCatalogView, {
      global: {
        plugins: [createI18n({ legacy: false, locale: 'pt-BR', messages: { 'pt-BR': pt } })],
        stubs: {
          Button: {
            props: ['label'],
            template: '<button type="button" @click="$emit(\'click\')">{{ label }}<slot/></button>',
          },
          Message: { template: '<div class="msg"><slot/></div>' },
          Select: true,
          Skeleton: true,
          DataTable: true,
          Column: true,
        },
      },
    })
    await flushPromises()

    await wrapper.get('#tab-catalog-gaps').trigger('click')
    await flushPromises()
    await wrapper.get('#gap-next').trigger('click')
    await flushPromises()
    expect(mocks.gaps).toHaveBeenLastCalledWith(expect.objectContaining({ limit: 48, offset: 48 }))
    await wrapper.get('#gaps-search-input').setValue('Frieren')
    await wrapper.get('.gaps-search-form').trigger('submit')
    await flushPromises()
    expect(mocks.gaps).toHaveBeenLastCalledWith(expect.objectContaining({ q: 'Frieren', offset: 0 }))
    wrapper.unmount()
  })
  it('renders ranked specials with local NZB coverage and syncs official collage', async () => {
    const wrapper = mount(AnimeCatalogView, {
      global: {
        plugins: [createI18n({ legacy: false, locale: 'pt-BR', messages: { 'pt-BR': pt } })],
        stubs: {
          Button: {
            props: ['label'],
            template: '<button type="button" @click="$emit(\'click\')">{{ label }}<slot/></button>',
          },
          Message: { template: '<div class="msg"><slot/></div>' },
          Select: true,
          Skeleton: true,
          DataTable: true,
          Column: true,
        },
      },
    })
    await flushPromises()

    expect(mocks.getMalTopAnime).toHaveBeenCalledWith('special', 18, false)
    expect(wrapper.text()).toContain('ONE PIECE FAN LETTER')
    expect(wrapper.text()).toContain('2 NZBs no catálogo')
    expect(wrapper.text()).toContain('Faltando no acervo')
    expect(wrapper.text()).toContain('1/2 com NZB')
    expect(wrapper.text()).not.toContain('At once stylish and surreal')

    const syncBtn = wrapper.findAll('button').find((b) => b.text().includes('Sincronizar Coleção Oficial'))
    expect(syncBtn).toBeDefined()
    await syncBtn?.trigger('click')
    await flushPromises()

    expect(mocks.syncMalCollage).toHaveBeenCalledWith('special', 12)
    expect(wrapper.text()).toContain('Top Especiais — MyAnimeList')
    wrapper.unmount()
  })
})
