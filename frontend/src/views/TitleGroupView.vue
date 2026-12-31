<template>
  <div v-if="titleGroupAndAssociatedData" id="title-group-view">
    <!-- PRINT 4: EPISODES VIEW (/title-group/:id?view=episodes) -->
    <div v-if="useNzbShowcase && isEpisodesView" class="nzb-episodes-page">
      <nav class="nzb-breadcrumb" :aria-label="pt ? 'Navegação estrutural' : 'Breadcrumb'">
        <RouterLink to="/anime" class="crumb-link">{{ pt ? 'Catálogo' : 'Catalog' }}</RouterLink>
        <span class="crumb-sep" aria-hidden="true">/</span>
        <RouterLink :to="`/title-group/${titleGroupAndAssociatedData.title_group.id}`" class="crumb-link">{{ shortTitle }}</RouterLink>
        <span class="crumb-sep" aria-hidden="true">/</span>
        <span class="crumb-current">{{ seasonLabel }}</span>
      </nav>

      <div class="episodes-layout">
        <aside class="episodes-left-poster">
          <img :src="posterImage" :alt="shortTitle" fetchpriority="high" class="poster-card-img" @error="onImgError" />
        </aside>

        <main class="episodes-center">
          <div class="flex flex-wrap justify-content-between align-items-center gap-2 mb-3">
            <h1 class="episodes-heading m-0">{{ pt ? 'Episódios' : 'Episodes' }}</h1>
            <RouterLink :to="`/title-group/${titleGroupAndAssociatedData.title_group.id}`" class="back-season-link text-sm">
              ← {{ pt ? 'Voltar para temporada completa' : 'Back to full season' }}
            </RouterLink>
          </div>

          <TitleCompletenessCard
            v-if="completeness && completeness.is_episodic"
            :completeness="completeness"
            :activeSeason="selectedSeason"
            :activeEpisode="selectedEpisode"
            compact
            @selectSeason="onSelectSeason"
            @selectEpisode="onSelectEpisode"
            @selectSeasonPack="onSelectSeasonPack"
            @requestMissing="onRequestMissing"
            @clearFilter="onClearCompletenessFilter"
          />

          <div v-if="episodeGroups.length" class="flex flex-wrap align-items-center gap-2 mb-3">
            <fieldset class="quality-list" :disabled="savingQuality">
              <legend>{{ pt ? 'Combinar critérios · todos obrigatórios' : 'Match all criteria' }}</legend>
              <label v-for="option in new Set([...versionOptions, ...preference])" :key="option"
                ><input type="checkbox" v-model="preference" :value="option" @change="changeQuality" />{{ option }}
                {{ versionOptions.includes(option) ? '' : pt ? '(indisponível)' : '(unavailable)' }}</label
              >
              <button type="button" class="quick-upload-pill" @click="resetQuality">
                {{ pt ? 'Mais recente' : 'Latest' }}
              </button>
              <div class="fallback-rule" v-for="(row, i) in alternatives" :key="i">
                <strong>{{ pt ? 'Alternativa' : 'Fallback' }} {{ i + 1 }}</strong>
                <button class="quick-upload-pill" @click="moveUpQuality(i)">{{ pt ? 'Subir prioridade' : 'Move up' }}</button>
                <button class="quick-upload-pill" @click="removeAlternative(i)">{{ pt ? 'Remover' : 'Remove' }}</button>
                <label v-for="option in new Set([...versionOptions, ...row])" :key="option"
                  ><input type="checkbox" v-model="alternatives[i]" :value="option" @change="changeQuality" />{{ option }}</label
                >
              </div>
              <button v-if="alternatives.length < 3" :disabled="!preference.length || incompleteRules" class="quick-upload-pill" @click="addAlternative">
                {{ pt ? '+ Alternativa' : '+ Fallback' }}
              </button>
              <div v-if="tooLong" role="alert">
                {{ pt ? 'Reduza os critérios para salvar (limite de 128 caracteres).' : 'Reduce criteria to save (128 character limit).' }}
              </div>
              <div v-if="incompleteRules">
                {{ pt ? 'Escolha ao menos um critério em cada prioridade.' : 'Choose at least one condition for each priority.' }}
              </div>
              <div v-else aria-live="polite">
                {{ matched.length }} {{ pt ? 'episódios compatíveis' : 'matching episodes' }}
                <span v-if="alternatives.length"> · {{ ranked.filter((x) => x.rank > 0).length }} {{ pt ? 'por alternativa' : 'via fallback' }}</span>
              </div>
            </fieldset>
            <button class="quick-upload-pill" :disabled="savingQuality || tooLong || incompleteRules || !matched.length" @click="persistQuality">
              {{ pt ? 'Salvar preferência' : 'Save preference' }}</button><span role="status">{{ qualityMessage }}</span>
            <button class="quick-upload-pill" :disabled="incompleteRules || !matched.length" @click="chooseVersions">
              {{ pt ? 'Uma versão por episódio' : 'One per episode' }}
            </button>
            <button class="quick-upload-pill" @click="selectedReleaseIds = []">{{ pt ? 'Limpar' : 'Clear' }}</button>
          </div>
          <div v-if="episodeGroups.length === 0" class="empty-episodes-box">
            <p class="m-0">{{ pt ? 'Nenhum episódio individual indexado ainda para este título.' : 'No individual episodes indexed yet for this title.' }}</p>
            <RouterLink to="/nzb/upload" class="inline-upload-link"> + {{ pt ? 'Enviar NZB de episódio' : 'Upload episode NZB' }} </RouterLink>
          </div>

          <div v-else class="episode-cards-list">
            <section v-for="(ep, idx) in episodeGroups" :key="ep.number" class="episode-card">
              <button type="button" class="episode-card-header" :aria-expanded="expandedEpisodes.includes(ep.number)" @click="toggleEpisodeExpand(ep.number)">
                <img
                  :src="episodeThumb(idx)"
                  :alt="`${pt ? 'Episódio' : 'Episode'} ${pad2(ep.number)}`"
                  class="episode-thumb"
                  loading="lazy"
                  @error="onImgError"
                />
                <div class="episode-header-text">
                  <div class="episode-title-line">
                    {{ pt ? 'Episódio' : 'Episode' }} {{ pad2(ep.number) }}<span v-if="ep.title"> — {{ ep.title }}</span>
                  </div>
                  <div class="episode-versions-count">
                    {{ ep.releases.length }}
                    {{
                      pt
                        ? ep.releases.length === 1
                          ? 'versão disponível'
                          : 'versões disponíveis'
                        : ep.releases.length === 1
                          ? 'version available'
                          : 'versions available'
                    }}
                  </div>
                </div>
                <i :class="expandedEpisodes.includes(ep.number) ? 'pi pi-chevron-up chevron-open' : 'pi pi-chevron-down chevron-closed'" aria-hidden="true" />
              </button>

              <div
                v-if="expandedEpisodes.includes(ep.number)"
                class="episode-versions-wrap"
                role="region"
                tabindex="0"
                :aria-label="`${pt ? 'Versões do Episódio' : 'Versions for Episode'} ${pad2(ep.number)}`"
              >
                <table class="versions-table">
                  <thead>
                    <tr>
                      <th class="col-check" scope="col">
                        <span class="sr-only">{{ pt ? 'Selecionar' : 'Select' }}</span>
                      </th>
                      <th scope="col">{{ pt ? 'Grupo' : 'Group' }}</th>
                      <th scope="col">{{ pt ? 'Fonte' : 'Source' }}</th>
                      <th scope="col">{{ pt ? 'Vídeo' : 'Video' }}</th>
                      <th scope="col">{{ pt ? 'Áudio' : 'Audio' }}</th>
                      <th scope="col">{{ pt ? 'Legenda' : 'Subtitles' }}</th>
                      <th scope="col" class="text-right">{{ pt ? 'Tamanho' : 'Size' }}</th>
                      <th scope="col" class="text-center">NZB</th>
                    </tr>
                  </thead>
                  <tbody>
                    <tr
                      v-for="rel in ep.releases"
                      :key="rel.id"
                      :class="{ 'is-selected-row': selectedReleaseIds.includes(rel.id) }"
                      @click="toggleReleaseSelection(rel.id)"
                    >
                      <td class="col-check" @click.stop>
                        <Checkbox
                          binary
                          :modelValue="selectedReleaseIds.includes(rel.id)"
                          :aria-label="rel.release_name"
                          @update:modelValue="toggleReleaseSelection(rel.id)"
                        />
                      </td>
                      <td>
                        <RouterLink :to="`/nzb/${rel.id}`" class="group-link" @click.stop>
                          {{ rel.release_group || rel.uploaded_by_username || 'Arcadia' }}
                        </RouterLink>
                      </td>
                      <td>{{ formatSourceLabel(rel.source) }}</td>
                      <td>{{ formatVideoSpec(rel) }}</td>
                      <td>{{ formatAudioSpec(rel) }}</td>
                      <td>{{ formatSubtitleSpec(rel) }}</td>
                      <td class="text-right font-medium">{{ formatSizePt(rel.total_size_bytes) }}</td>
                      <td class="text-center" @click.stop>
                        <button
                          type="button"
                          class="icon-dl-btn"
                          :aria-label="`${pt ? 'Baixar' : 'Download'} ${rel.release_name}`"
                          @click="onDownloadSingle(rel)"
                        >
                          <i class="pi pi-download" />
                        </button>
                      </td>
                    </tr>
                  </tbody>
                </table>
              </div>
            </section>
          </div>
        </main>

        <aside class="episodes-selection-sidebar">
          <div class="selection-sticky-card">
            <img :src="selectionPreviewBanner" :alt="shortTitle" class="selection-art" @error="onImgError" />
            <div class="selection-body">
              <div class="selection-anime-title">{{ shortTitle }}, {{ seasonLabel }}</div>
              <hr class="selection-divider" />
              <h2 class="section-mint-heading">{{ pt ? 'Seleção' : 'Selection' }}</h2>
              <div class="selection-count-row">
                <i class="pi pi-download" aria-hidden="true" />
                <span>
                  {{ selectedReleaseIds.length }}
                  {{
                    pt
                      ? selectedReleaseIds.length === 1
                        ? 'NZB selecionado'
                        : 'NZBs selecionados'
                      : selectedReleaseIds.length === 1
                        ? 'NZB selected'
                        : 'NZBs selected'
                  }}
                </span>
              </div>
              <div v-if="selectedTotalBytes > 0" class="selection-size-note">{{ pt ? 'Total:' : 'Total:' }} {{ formatSizePt(selectedTotalBytes) }}</div>

              <button type="button" class="btn-mint-full" :disabled="selectedReleaseIds.length === 0 || downloadingBatch" @click="downloadSelectedNzbs">
                <i class="pi pi-download" aria-hidden="true" />
                <span>{{ pt ? 'Baixar NZB' : 'Download NZB' }}</span>
              </button>

              <button type="button" class="btn-sab-full" :disabled="selectedReleaseIds.length === 0 || pushingSab" @click="pushSelectedToSabnzbd">
                <i class="pi pi-external-link" aria-hidden="true" />
                <span>{{ sabButtonLabel }}</span>
              </button>
            </div>
          </div>
        </aside>
      </div>
    </div>

    <!-- PRINT 5: TITLE / SEASON OVERVIEW (/title-group/:id) -->
    <div v-else-if="useNzbShowcase" class="nzb-title-overview">
      <div class="overview-grid">
        <main class="overview-main">
          <h1 class="overview-title">
            <span class="overview-title-primary">{{ shortTitle }}</span>
            <span class="overview-title-rest"> — {{ seasonWithYearLabel }}</span>
          </h1>

          <div class="overview-hero-frame">
            <img
              :src="wideBannerImage"
              :alt="titleGroupAndAssociatedData.title_group.name"
              fetchpriority="high"
              class="overview-hero-img"
              @error="onImgError"
            />
          </div>

          <section class="overview-section">
            <h2 class="section-mint-heading">{{ pt ? 'Sinopse' : 'Synopsis' }}</h2>
            <div v-if="hasRichBbcode" class="synopsis-body">
              <BBCodeRenderer :content="titleGroupAndAssociatedData.title_group.description" />
            </div>
            <p v-else class="synopsis-body m-0">{{ cleanSynopsis }}</p>
          </section>

          <hr class="overview-divider" />

          <section id="season-packs-section" class="overview-section" :class="{ 'is-pack-highlighted': packHighlightActive }">
            <div class="flex flex-wrap justify-content-between align-items-center gap-2 mb-3">
              <h2 class="section-mint-heading m-0">
                {{
                  titleGroupAndAssociatedData.title_group.content_type === 'movie'
                    ? pt
                      ? 'Releases disponíveis'
                      : 'Available releases'
                    : pt
                      ? 'Pacotes da temporada'
                      : 'Season packs'
                }}
              </h2>
              <button type="button" class="quick-upload-pill" @click="uploadTorrent">+ {{ pt ? 'Enviar NZB' : 'Upload NZB' }}</button>
            </div>

            <div v-if="seasonPackGroups.length > 0" class="source-groups-stack">
              <div v-for="grp in seasonPackGroups" :key="grp.sourceKey" class="source-group-card">
                <div class="source-group-header">
                  <i :class="grp.icon" aria-hidden="true" />
                  <span>{{ grp.label }}</span>
                </div>
                <div class="source-group-rows">
                  <div v-for="rel in grp.items" :key="rel.id" class="pack-row">
                    <div class="pack-row-left">
                      <i class="pi pi-folder pack-folder-icon" aria-hidden="true" />
                      <RouterLink :to="`/nzb/${rel.id}`" class="pack-row-title-link">
                        <span class="pack-base-name">{{ formatPackBaseTitle(rel, grp.label) }}</span>
                        <span class="pack-spec-inline">{{ formatPackSpecString(rel) }}</span>
                      </RouterLink>
                    </div>
                    <div class="pack-row-right">
                      <span class="pack-size">{{ formatSizePt(rel.total_size_bytes) }}</span>
                      <span class="pack-vsep" aria-hidden="true" />
                      <button
                        type="button"
                        class="pack-nzb-btn"
                        :aria-label="`${pt ? 'Baixar' : 'Download'} ${rel.release_name}`"
                        @click="onDownloadSingle(rel)"
                      >
                        <i class="pi pi-download" aria-hidden="true" />
                        <span>NZB</span>
                      </button>
                    </div>
                  </div>
                </div>
              </div>
            </div>
            <p v-else class="text-sm opacity-70 m-0">
              {{ pt ? 'Nenhum pacote publicado ainda para este título.' : 'No season packs uploaded yet for this title.' }}
            </p>

            <div v-if="episodeSwitchCount > 0" class="episodes-cta-wrap">
              <RouterLink :to="{ path: `/title-group/${titleGroupAndAssociatedData.title_group.id}`, query: { view: 'episodes' } }" class="episodes-cta-link">
                <span>{{ pt ? `Ver ${episodeSwitchCount} episódios` : `View ${episodeSwitchCount} episodes` }}</span>
                <i class="pi pi-arrow-right" aria-hidden="true" />
              </RouterLink>
            </div>
          </section>

          <TitleCompletenessCard
            v-if="completeness && completeness.is_episodic"
            class="mt-4"
            :completeness="completeness"
            :activeSeason="packSeasonFilter ?? selectedSeason"
            :activeEpisode="selectedEpisode"
            @selectSeason="onSelectSeason"
            @selectEpisode="onSelectEpisode"
            @selectSeasonPack="onSelectSeasonPack"
            @requestMissing="onRequestMissing"
            @clearFilter="onClearCompletenessFilter"
          />

          <Accordion class="mt-4 dense-accordion">
            <AccordionPanel value="community">
              <AccordionHeader>
                {{
                  pt
                    ? `Comunidade, comentários (${titleGroupAndAssociatedData.title_group_comments.length}) e tabela técnica`
                    : `Community, comments (${titleGroupAndAssociatedData.title_group_comments.length}) & technical table`
                }}
              </AccordionHeader>
              <AccordionContent>
                <div class="flex flex-column gap-3 pt-2">
                  <TitleGroupNzbTable
                    v-if="nzbReleases.length > 0"
                    :showActionBtns="true"
                    :title_group="titleGroupAndAssociatedData.title_group"
                    :editionGroups="titleGroupAndAssociatedData.edition_groups"
                    :nzbReleases="nzbReleases"
                    :sortBy
                    :preview="false"
                    @mediaAttributesChanged="refreshAndCompleteMissingAttributes"
                    @editionGroupDeleted="editionGroupDeleted"
                    @nzbDeleted="onNzbDeleted"
                  />
                  <TitleGroupTable
                    v-if="hasTorrents"
                    :showActionBtns="true"
                    :title_group="titleGroupAndAssociatedData.title_group"
                    :editionGroups="titleGroupAndAssociatedData.edition_groups"
                    :sortBy
                    :preview="false"
                    :seriesName="titleGroupAndAssociatedData.series?.name"
                    :artistNames="titleGroupAndAssociatedData.affiliated_artists.map((a) => a.artist.name)"
                    @mediaAttributesChanged="refreshAndCompleteMissingAttributes"
                    @editionGroupDeleted="editionGroupDeleted"
                  />
                  <TitleGroupRatings
                    v-if="
                      titleGroupAndAssociatedData.title_group.public_ratings.length > 0 ||
                      titleGroupAndAssociatedData.title_group.user_rating_count > 0 ||
                      userStore.permissions.includes('rate_title_groups') ||
                      (userStore.permissions.includes('use_maintenance_tools') && titleGroupAndAssociatedData.title_group.external_links.some(isRatableLink))
                    "
                    :key="titleGroupAndAssociatedData.title_group.id"
                    :titleGroupId="titleGroupAndAssociatedData.title_group.id"
                    :publicRatings="titleGroupAndAssociatedData.title_group.public_ratings"
                    :userRatingAverage="titleGroupAndAssociatedData.title_group.user_rating_average ?? null"
                    :userRatingCount="titleGroupAndAssociatedData.title_group.user_rating_count"
                    :ownRating="titleGroupAndAssociatedData.own_rating ?? null"
                    :externalLinks="titleGroupAndAssociatedData.title_group.external_links"
                    @ownRatingSaved="ownRatingSaved"
                    @ratingDeleted="ratingDeleted"
                    @publicRatingsRefetched="titleGroupAndAssociatedData.title_group.public_ratings = $event"
                  />
                  <TitleGroupComments
                    :comments="titleGroupAndAssociatedData.title_group_comments"
                    :isSubscribedToComments="titleGroupAndAssociatedData.is_subscribed_to_comments"
                    @newComment="newComment"
                    @commentEdited="commentEdited"
                    @commentDeleted="commentDeleted"
                    @subscribed="titleGroupAndAssociatedData!.is_subscribed_to_comments = true"
                  />
                </div>
              </AccordionContent>
            </AccordionPanel>
          </Accordion>
        </main>

        <aside class="overview-sidebar">
          <div class="poster-meta-card">
            <img :src="posterImage" :alt="shortTitle" class="sidebar-poster-img" @error="onImgError" />

            <dl class="meta-table">
              <div class="meta-row">
                <dt class="meta-label">
                  <i class="pi pi-video" aria-hidden="true" />
                  <span>{{ pt ? 'Estúdio' : 'Studio' }}</span>
                </dt>
                <dd class="meta-value">{{ studioLabel }}</dd>
              </div>
              <div class="meta-row">
                <dt class="meta-label">
                  <i class="pi pi-calendar" aria-hidden="true" />
                  <span>{{ pt ? 'Ano' : 'Year' }}</span>
                </dt>
                <dd class="meta-value">{{ releaseYearLabel }}</dd>
              </div>
              <div class="meta-row">
                <dt class="meta-label">
                  <i class="pi pi-desktop" aria-hidden="true" />
                  <span>{{ pt ? 'Formato' : 'Format' }}</span>
                </dt>
                <dd class="meta-value">{{ formatKindLabel }}</dd>
              </div>
              <div class="meta-row">
                <dt class="meta-label">
                  <i class="pi pi-link" aria-hidden="true" />
                  <span>Links</span>
                </dt>
                <dd class="meta-value meta-links">
                  <template v-if="resolvedExternalLinks.length > 0">
                    <a v-for="lnk in resolvedExternalLinks" :key="lnk.href" :href="lnk.href" target="_blank" rel="noopener noreferrer" class="ext-link-chip">
                      <span>{{ lnk.label }}</span>
                      <i class="pi pi-arrow-up-right ext-arrow" aria-hidden="true" />
                    </a>
                  </template>
                  <span v-else class="opacity-70">—</span>
                </dd>
              </div>
            </dl>

            <div class="sidebar-quick-actions">
              <button
                type="button"
                class="sidebar-action-btn"
                @click="titleGroupAndAssociatedData.bookmark_id ? removeBookmark(titleGroupAndAssociatedData.bookmark_id) : (bookmarkDialogVisible = true)"
              >
                <i :class="titleGroupAndAssociatedData.bookmark_id ? 'pi pi-bookmark-fill' : 'pi pi-bookmark'" />
                <span>{{ titleGroupAndAssociatedData.bookmark_id ? (pt ? 'Salvo' : 'Saved') : pt ? 'Favoritar' : 'Bookmark' }}</span>
              </button>
              <button type="button" class="sidebar-action-btn" @click="toggleTorrentSubscription">
                <i :class="titleGroupAndAssociatedData.is_subscribed_to_torrents ? 'pi pi-bell-slash' : 'pi pi-bell'" />
                <span>{{ titleGroupAndAssociatedData.is_subscribed_to_torrents ? (pt ? 'Com alerta' : 'Subscribed') : pt ? 'Alertar' : 'Alert' }}</span>
              </button>
              <button
                v-if="titleGroupAndAssociatedData.title_group.created_by_id === userStore.id || userStore.permissions.includes('edit_title_group')"
                type="button"
                class="sidebar-action-btn"
                @click="editTitleGroupDialogVisible = true"
              >
                <i class="pi pi-pen-to-square" />
                <span>{{ t('general.edit') }}</span>
              </button>
            </div>
          </div>
        </aside>
      </div>
    </div>

    <!-- LEGACY ARCADIA FALLBACK (non-NZB / legacy torrent-only titles) -->
    <div v-else class="with-sidebar">
      <div class="main flex flex-column gap-3">
        <div>
          <TitleGroupSlimHeader
            bold
            :titleGroup="titleGroupAndAssociatedData.title_group"
            :series="titleGroupAndAssociatedData.series"
            :affiliatedArtists="titleGroupAndAssociatedData.affiliated_artists.map((artist) => ({ artist_id: artist.artist.id, name: artist.artist.name }))"
            class="slim-header title"
          />
          <div class="actions">
            <div>
              <i v-if="togglingTorrentSubscription" class="pi pi-hourglass" />
              <i
                v-else
                v-tooltip.top="t(`title_group.${titleGroupAndAssociatedData.is_subscribed_to_torrents ? 'un' : ''}subscribe_to_torrents`)"
                :class="`pi pi-bell${titleGroupAndAssociatedData.is_subscribed_to_torrents ? '-slash' : ''}`"
                @click="toggleTorrentSubscription"
              />
              <span class="icon-letter">T</span>
              <i v-if="togglingCommentSubscription" class="pi pi-hourglass" />
              <i
                v-else
                v-tooltip.top="t(`title_group.${titleGroupAndAssociatedData.is_subscribed_to_comments ? 'un' : ''}subscribe_to_comments`)"
                :class="`pi pi-bell${titleGroupAndAssociatedData.is_subscribed_to_comments ? '-slash' : ''}`"
                @click="toggleCommentSubscription"
              />
              <span class="icon-letter">C</span>
              <i v-if="removingBookmark" class="pi pi-hourglass" />
              <i
                v-else-if="titleGroupAndAssociatedData.bookmark_id"
                v-tooltip.top="t('general.unbookmark')"
                class="pi pi-bookmark slashed"
                @click="removeBookmark(titleGroupAndAssociatedData.bookmark_id)"
              />
              <i v-else v-tooltip.top="t('general.bookmark')" class="pi pi-bookmark" @click="bookmarkDialogVisible = true" />
            </div>
            <div>
              <i
                v-if="titleGroupAndAssociatedData.title_group.created_by_id === userStore.id || userStore.permissions.includes('edit_title_group')"
                v-tooltip.top="t('general.edit')"
                class="pi pi-pen-to-square"
                @click="editTitleGroupDialogVisible = true"
              />
              <i
                v-if="userStore.permissions.includes('delete_title_group')"
                v-tooltip.top="t('general.delete')"
                class="pi pi-trash"
                @click="deleteTitleGroupDialogVisible = true"
              />
              <i
                v-if="userStore.permissions.includes('merge_title_group') || userStore.id === titleGroupAndAssociatedData.title_group.created_by_id"
                v-tooltip.top="t('title_group.merge_title_group')"
                class="pi pi-arrow-down-left-and-arrow-up-right-to-center"
                @click="mergeTitleGroupDialogVisible = true"
              />
              <i v-tooltip.top="t('torrent.add_format')" class="pi pi-upload" @click="uploadTorrent" />
              <i v-tooltip.top="t('torrent.request_format')" class="pi pi-shopping-cart" @click="requestTorrent" />
              <i v-tooltip.top="t('collage.add_collage_to_entry', 2)" class="pi pi-folder-plus" @click="addCollagesDialogVisible = true" />
            </div>
            <FloatLabel class="sort-by-select" variant="on">
              <Select v-model="sortBy" inputId="sort_by" :options="selectableSortingOptions" class="select" size="small">
                <template #option="slotProps">
                  <span>{{ t(`torrent.${slotProps.option}`) }}</span>
                </template>
                <template #value="slotProps">
                  <span>{{ t(`torrent.${slotProps.value}`) }}</span>
                </template>
              </Select>
              <label for="sort_by">{{ t('general.sort_by') }}</label>
            </FloatLabel>
          </div>
          <TitleGroupTable
            :showActionBtns="true"
            :title_group="titleGroupAndAssociatedData.title_group"
            :editionGroups="titleGroupAndAssociatedData.edition_groups"
            :sortBy
            :preview="false"
            :seriesName="titleGroupAndAssociatedData.series?.name"
            :artistNames="titleGroupAndAssociatedData.affiliated_artists.map((a) => a.artist.name)"
            @mediaAttributesChanged="refreshAndCompleteMissingAttributes"
            @editionGroupDeleted="editionGroupDeleted"
          />
        </div>
        <ContentContainer v-if="titleGroupAndAssociatedData.title_group.screenshots.length !== 0" :container-title="t('general.screenshots')">
          <CustomGalleria :images="titleGroupAndAssociatedData.title_group.screenshots" />
        </ContentContainer>
        <Accordion v-if="titleGroupAndAssociatedData.collages.length != 0" value="0" class="dense-accordion">
          <AccordionPanel value="0">
            <AccordionHeader> {{ t('collage.collage', 2) }} ({{ titleGroupAndAssociatedData.collages.length }}) </AccordionHeader>
            <AccordionContent>
              <CollagesTable :collages="titleGroupAndAssociatedData.collages" addedBy />
            </AccordionContent>
          </AccordionPanel>
        </Accordion>
        <Accordion v-if="titleGroupAndAssociatedData.torrent_requests.length != 0" value="0" class="dense-accordion">
          <AccordionPanel value="0">
            <AccordionHeader> {{ t('torrent.requests') }} ({{ titleGroupAndAssociatedData.torrent_requests.length }}) </AccordionHeader>
            <AccordionContent>
              <TorrentRequestsTable :torrentRequests="titleGroupAndAssociatedData.torrent_requests" displayFilled />
            </AccordionContent>
          </AccordionPanel>
        </Accordion>
        <EmbeddedLinks
          v-if="Object.keys(titleGroupAndAssociatedData.title_group.trailers).length > 0"
          :links="titleGroupAndAssociatedData.title_group.trailers"
        />
        <ContentContainer :container-title="t('title_group.description')">
          <div class="title-group-description">
            <BBCodeRenderer :content="titleGroupAndAssociatedData.title_group.description" />
          </div>
          <div v-for="edition_group in titleGroupAndAssociatedData.edition_groups" :key="edition_group.id">
            <div v-if="edition_group.description" class="edition-description">
              <div class="edition-group-slug"><EditionGroupSlug :editionGroup="edition_group" /></div>
              <BBCodeRenderer :content="edition_group.description" />
            </div>
          </div>
        </ContentContainer>
        <ContentContainer
          v-if="userStore.permissions.includes('link_similar_title_group') || titleGroupAndAssociatedData.similar_title_groups.length != 0"
          :container-title="t('title_group.similar_titles')"
          class="similar-titles"
        >
          <template #top-right>
            <i
              v-if="userStore.permissions.includes('link_similar_title_group')"
              v-tooltip.top="t('title_group.link_similar_title')"
              class="pi pi-plus"
              @click="linkSimilarTitleDialogVisible = true"
            />
          </template>
          <div v-if="titleGroupAndAssociatedData.similar_title_groups.length != 0" class="similar-titles-list">
            <div v-for="similar in titleGroupAndAssociatedData.similar_title_groups" :key="similar.id" class="similar-title">
              <RouterLink v-tooltip.top="similarTitleTooltip(similar)" :to="`/title-group/${similar.id}`">
                <LoadingImage noPreview :imageLink="similar.cover" :fallback="defaultCover" :alt="similar.name" class="similar-title-cover" />
              </RouterLink>
              <i
                v-if="userStore.permissions.includes('unlink_similar_title_group')"
                v-tooltip.top="t('title_group.unlink_similar_title')"
                class="pi pi-times-circle unlink-icon"
                @click="confirmAction(t('title_group.unlink_similar_title'), () => unlinkSimilarTitle(similar.id))"
              />
            </div>
          </div>
        </ContentContainer>
        <TitleGroupComments
          :comments="titleGroupAndAssociatedData.title_group_comments"
          :isSubscribedToComments="titleGroupAndAssociatedData.is_subscribed_to_comments"
          @newComment="newComment"
          @commentEdited="commentEdited"
          @commentDeleted="commentDeleted"
          @subscribed="titleGroupAndAssociatedData!.is_subscribed_to_comments = true"
        />
      </div>
      <div class="sidebar">
        <TitleGroupSidebar
          v-model:relatedThreads="titleGroupAndAssociatedData.related_threads"
          :title_group="titleGroupAndAssociatedData.title_group"
          :inSameMasterGroup="titleGroupAndAssociatedData.in_same_master_group"
          :affiliatedArtists="titleGroupAndAssociatedData.affiliated_artists"
          :affiliatedEntities="titleGroupAndAssociatedData.affiliated_entities"
          :series="titleGroupAndAssociatedData.series"
          editAffiliationBtns
          @edit-affiliated-artists-clicked="editAffiliatedArtistsDialogVisible = true"
          @tag-applied="titleGroupAndAssociatedData.title_group.tags.push($event)"
          @tag-removed="titleGroupAndAssociatedData.title_group.tags = titleGroupAndAssociatedData.title_group.tags.filter((tag_name) => $event != tag_name)"
          @series-removed="titleGroupAndAssociatedData.series = { id: 0, name: '' }"
        />
      </div>
    </div>

    <!-- SHARED DIALOGS -->
    <Dialog v-model:visible="editAffiliatedArtistsDialogVisible" modal :header="t('title_group.edit_affiliated_artists')">
      <EditArtistsModal
        :artists-affiliations="
          titleGroupAndAssociatedData.affiliated_artists.length === 0
            ? [{ artist_id: 0, nickname: null, roles: [], title_group_id: 0 }]
            : titleGroupAndAssociatedData.affiliated_artists
        "
        :content-type="titleGroupAndAssociatedData.title_group.content_type"
        :title-group-id="titleGroupAndAssociatedData.title_group.id"
        @cancelled="editAffiliatedArtistsDialogVisible = false"
        @done="affiliatedArtistsEdited"
      />
    </Dialog>
    <Dialog
      v-model:visible="editTitleGroupDialogVisible"
      closeOnEscape
      modal
      :header="t('title_group.edit_title_group')"
      :style="{ width: '60vw' }"
      :breakpoints="{ '767px': '100vw' }"
    >
      <CreateOrEditTitleGroup
        v-if="titleGroupAndAssociatedData"
        :initialTitleGroup="titleGroupAndAssociatedData.title_group"
        editMode
        @done="titleGroupEdited"
      />
    </Dialog>
    <Dialog
      v-model:visible="missingAttributesDialogVisible"
      modal
      :header="t('title_group.complete_missing_attributes')"
      @hide="titleGroupIdToCheckForMissingAttributes = null"
    >
      <CompleteMissingAttributesDialog
        v-if="torrentMissingAttributes"
        :torrent="torrentMissingAttributes.torrent"
        :editionGroupDetails="torrentMissingAttributes.editionGroupDetails"
        @completed="fetchTitleGroup"
      />
    </Dialog>
    <Dialog v-model:visible="addCollagesDialogVisible" modal :header="t('collage.add_collage_to_entry', 2)">
      <AddCollagesToEntryDialog :titleGroupId="titleGroupAndAssociatedData.title_group.id" @addedEntries="onCollagesAdded" />
    </Dialog>
    <LinkSimilarTitleGroupDialog
      v-model:visible="linkSimilarTitleDialogVisible"
      :titleGroupId="titleGroupAndAssociatedData.title_group.id"
      :linkedTitleGroupIds="titleGroupAndAssociatedData.similar_title_groups.map((s) => s.id)"
      @linked="similarTitleLinked"
    />
    <Dialog v-model:visible="deleteTitleGroupDialogVisible" closeOnEscape modal :header="t('title_group.delete_title_group')">
      <DeleteDialog
        :message="t('title_group.confirm_delete_title_group')"
        :action="() => deleteTitleGroup(titleGroupAndAssociatedData!.title_group.id)"
        :successMessage="t('title_group.title_group_deleted_success')"
        @deleted="titleGroupDeleted"
      />
    </Dialog>
    <Dialog v-model:visible="mergeTitleGroupDialogVisible" closeOnEscape modal :header="t('title_group.merge_title_group')">
      <MergeTitleGroupDialog :titleGroupId="titleGroupAndAssociatedData.title_group.id" :sourceData="titleGroupAndAssociatedData" @merged="titleGroupMerged" />
    </Dialog>
    <Dialog v-model:visible="bookmarkDialogVisible" closeOnEscape modal :header="t('general.bookmark')">
      <BookmarkTitleGroupDialog :titleGroupId="titleGroupAndAssociatedData.title_group.id" @bookmarked="titleGroupBookmarked" />
    </Dialog>
  </div>
  <SidebarPageSkeleton v-else>
    <SkeletonList :count="3" height="12rem" class="gap-3" />
  </SidebarPageSkeleton>
</template>

<script setup lang="ts">
import { legacyTracker } from '@/services/legacy'

import defaultCover from '@/assets/default_cover'
import LoadingImage from '@/components/LoadingImage.vue'
import SkeletonList from '@/components/SkeletonList.vue'
import SidebarPageSkeleton from '@/components/SidebarPageSkeleton.vue'
import { config, isRatableLink } from '@/config'
import { computed, defineAsyncComponent, nextTick, ref, watch } from 'vue'
import { useUserStore } from '@/stores/user'
import BBCodeRenderer from '@/components/community/BBCodeRenderer.vue'
import TitleGroupComments from '@/components/title_group/TitleGroupComments.vue'
import TitleGroupSidebar from '@/components/title_group/TitleGroupSidebar.vue'
import ContentContainer from '@/components/ContentContainer.vue'
import TitleGroupTable from '@/components/title_group/TitleGroupTable.vue'
import TitleGroupNzbTable from '@/components/title_group/TitleGroupNzbTable.vue'
import TitleCompletenessCard from '@/components/title_group/TitleCompletenessCard.vue'
import {
  downloadNzbFile,
  getTitleAnimeMetadata,
  getTitleGroupCompleteness,
  listNzbPushTargets,
  pushNzbToIntegration,
  searchNzbReleases,
  type NzbPushTargetRow,
  type NzbReleaseSummary,
  type NzbTitleAnimeMetadataRow,
  type TitleCompletenessResponse,
} from '@/services/api/nzbService'
import TorrentRequestsTable from '@/components/torrent_request/TorrentRequestsTable.vue'
import Accordion from 'primevue/accordion'
import AccordionPanel from 'primevue/accordionpanel'
import AccordionHeader from 'primevue/accordionheader'
import AccordionContent from 'primevue/accordioncontent'
import TitleGroupSlimHeader from '@/components/title_group/TitleGroupSlimHeader.vue'
import { useTitleGroupStore } from '@/stores/titleGroup'
import TitleGroupRatings from '@/components/title_group/TitleGroupRatings.vue'
import FloatLabel from 'primevue/floatlabel'
import Select from 'primevue/select'
const CustomGalleria = defineAsyncComponent(() => import('@/components/CustomGalleria.vue'))
import { RouterLink, onBeforeRouteLeave, useRoute, useRouter } from 'vue-router'
import { isTorrentMissingAttributes } from '@/services/helpers'
import EditionGroupSlug from '@/components/edition_group/EditionGroupSlug.vue'
import { useI18n } from 'vue-i18n'
import { useConfirmAction } from '@/composables/useConfirmAction'
import { showToast } from '@/main'
const EditArtistsModal = defineAsyncComponent(() => import('@/components/artist/EditArtistsModal.vue'))
import { Checkbox, Dialog } from 'primevue'
const EmbeddedLinks = defineAsyncComponent(() => import('@/components/title_group/EmbeddedLinks.vue'))
const CreateOrEditTitleGroup = defineAsyncComponent(() => import('@/components/title_group/CreateOrEditTitleGroup.vue'))
import { useEditionGroupStore } from '@/stores/editionGroup'
const AddCollagesToEntryDialog = defineAsyncComponent(() => import('@/components/collage/AddCollagesToEntryDialog.vue'))
const CollagesTable = defineAsyncComponent(() => import('@/components/collage/CollagesTable.vue'))
const LinkSimilarTitleGroupDialog = defineAsyncComponent(() => import('@/components/title_group/LinkSimilarTitleGroupDialog.vue'))
const DeleteDialog = defineAsyncComponent(() => import('@/components/DeleteDialog.vue'))
const MergeTitleGroupDialog = defineAsyncComponent(() => import('@/components/title_group/MergeTitleGroupDialog.vue'))
const CompleteMissingAttributesDialog = defineAsyncComponent(() => import('@/components/title_group/CompleteMissingAttributesDialog.vue'))
const BookmarkTitleGroupDialog = defineAsyncComponent(() => import('@/components/title_group/BookmarkTitleGroupDialog.vue'))
import {
  createTitleGroupCommentsSubscription,
  createTitleGroupTorrentsSubscription,
  deleteTitleGroup,
  getTitleGroup,
  removeTitleGroupBookmark,
  removeTitleGroupCommentsSubscription,
  removeTitleGroupTorrentsSubscription,
  unlinkSimilarTitleGroups,
  type AffiliatedArtistHierarchy,
  type EditedTitleGroupComment,
  type SimilarTitleGroupLite,
  type TitleGroup,
  type TitleGroupAndAssociatedData,
  type TitleGroupBookmark,
  type TitleGroupCollage,
  type TitleGroupCommentHierarchy,
  type TitleGroupRating,
  type TitleGroupRatingHierarchy,
} from '@/services/api-schema'

interface EpisodeGroupCard {
  number: number
  title: string
  releases: NzbReleaseSummary[]
}

const FICTIONAL_EPISODE_TITLES: Record<string, Record<number, string>> = {
  frieren: {
    1: 'O fim da aventura',
    2: 'Uma nova jornada',
    3: 'A vila do norte',
    4: 'O exame de mago',
  },
}

const router = useRouter()
const route = useRoute()
const { t, locale } = useI18n()
const pt = computed(() => locale.value === 'pt-BR')
const confirmAction = useConfirmAction()

const editAffiliatedArtistsDialogVisible = ref(false)
const addCollagesDialogVisible = ref(false)
const linkSimilarTitleDialogVisible = ref(false)
const deleteTitleGroupDialogVisible = ref(false)
const mergeTitleGroupDialogVisible = ref(false)
const bookmarkDialogVisible = ref(false)
const userStore = useUserStore()
const titleGroupStore = useTitleGroupStore()
const editTitleGroupDialogVisible = ref(false)

const selectableSortingOptions = ['edition', 'size', 'seeders', 'times_completed', 'created_at']

const titleGroupAndAssociatedData = ref<TitleGroupAndAssociatedData>()
const nzbReleases = ref<NzbReleaseSummary[]>([])
const animeMetadata = ref<NzbTitleAnimeMetadataRow | null>(null)
const completeness = ref<TitleCompletenessResponse | null>(null)
const pushTargets = ref<NzbPushTargetRow[]>([])
const expandedEpisodes = ref<number[]>([])
const selectedReleaseIds = ref<number[]>([])
const downloadingBatch = ref(false)
const pushingSab = ref(false)
const packHighlightActive = ref(false)

function parseQueryNonNegInt(val: unknown): number | null {
  if (typeof val !== 'string' && typeof val !== 'number') return null
  const str = String(val).trim()
  if (!/^\d+$/.test(str)) return null
  const n = Number.parseInt(str, 10)
  return Number.isSafeInteger(n) && n >= 0 ? n : null
}

const selectedSeason = computed(() => parseQueryNonNegInt(route.query.season))
const selectedEpisode = computed(() => parseQueryNonNegInt(route.query.episode))
const packSeasonFilter = computed(() => parseQueryNonNegInt(route.query.pack_season))

const hasTorrents = computed(() => (titleGroupAndAssociatedData.value?.edition_groups ?? []).some((eg) => eg.torrents.length > 0))
const useNzbShowcase = computed(() => {
  if (nzbReleases.value.length > 0) return true
  if (!legacyTracker || !hasTorrents.value) return true
  const tags = titleGroupAndAssociatedData.value?.title_group.tags ?? []
  return tags.some((tag) => tag.toLowerCase() === 'anime')
})
const isEpisodesView = computed(() => route.query.view === 'episodes')

const sortBy = ref('edition')
const togglingTorrentSubscription = ref(false)
const togglingCommentSubscription = ref(false)
const removingBookmark = ref(false)
const siteName = config.site_name

function onImgError(e: Event) {
  if (e.target instanceof HTMLImageElement && e.target.src !== defaultCover) {
    e.target.src = defaultCover
  }
}

function pad2(n: number): string {
  return String(n).padStart(2, '0')
}

const shortTitle = computed(() => {
  const raw = titleGroupAndAssociatedData.value?.title_group.name ?? ''
  return raw.split(/\s+[—–-]\s+/)[0].trim() || raw
})

const releaseYearLabel = computed(() => {
  const tg = titleGroupAndAssociatedData.value?.title_group
  const yr = tg?.original_release_date?.slice(0, 4)
  if (yr && /^\d{4}$/.test(yr)) return yr
  const nzbYr = nzbReleases.value.find((r) => r.year)?.year
  return nzbYr ? String(nzbYr) : '—'
})

const detectedAnimeFormat = computed<'Movie' | 'Special' | 'OVA' | 'ONA' | 'TV' | null>(() => {
  const metaFmt = animeMetadata.value?.format_kind?.trim().toLowerCase()
  if (metaFmt === 'filme' || metaFmt === 'movie') return 'Movie'
  if (metaFmt === 'especial' || metaFmt === 'special') return 'Special'
  if (metaFmt === 'ova') return 'OVA'
  if (metaFmt === 'ona') return 'ONA'

  const tg = titleGroupAndAssociatedData.value?.title_group
  if (!tg) return null
  if (tg.content_type === 'movie') return 'Movie'
  const lowerTags = tg.tags.map((tag) => tag.toLowerCase())
  if (lowerTags.includes('especial') || lowerTags.includes('special') || nzbReleases.value.some((r) => r.special_kind?.toLowerCase() === 'special')) {
    return 'Special'
  }
  if (lowerTags.includes('ova') || (nzbReleases.value.length > 0 && nzbReleases.value.every((r) => r.special_kind?.toLowerCase() === 'ova'))) {
    return 'OVA'
  }
  if (lowerTags.includes('ona')) return 'ONA'
  return null
})

const seasonLabel = computed(() => {
  const tg = titleGroupAndAssociatedData.value?.title_group
  if (!tg) return ''
  const parts = tg.name.split(/\s+[—–-]\s+/)
  if (parts.length > 1) {
    return parts
      .slice(1)
      .join(' — ')
      .replace(/\s*\(\d{4}\)\s*$/, '')
      .trim()
  }
  const kind = detectedAnimeFormat.value
  if (kind === 'Movie') return pt.value ? 'Filme' : 'Movie'
  if (kind === 'Special') return pt.value ? 'Especial' : 'Special'
  if (kind === 'OVA') return 'OVA'
  if (kind === 'ONA') return 'ONA'
  const firstSeason = nzbReleases.value.find((r) => r.season !== null)?.season ?? 1
  return pt.value ? `${firstSeason}ª temporada` : `Season ${firstSeason}`
})

const seasonWithYearLabel = computed(() => {
  const yr = releaseYearLabel.value
  const base = seasonLabel.value
  if (yr !== '—' && !base.includes(yr)) {
    return `${base} (${yr})`
  }
  return base
})

const posterImage = computed(() => {
  const tg = titleGroupAndAssociatedData.value?.title_group
  return tg?.covers[0] || nzbReleases.value.find((r) => r.cover_url)?.cover_url || defaultCover
})

const wideBannerImage = computed(() => {
  const tg = titleGroupAndAssociatedData.value?.title_group
  return tg?.screenshots[0] || tg?.covers[0] || posterImage.value
})

const selectionPreviewBanner = computed(() => {
  const tg = titleGroupAndAssociatedData.value?.title_group
  return tg?.screenshots[0] || posterImage.value
})

function episodeThumb(idx: number): string {
  const shots = titleGroupAndAssociatedData.value?.title_group.screenshots ?? []
  if (shots.length > 1) {
    return shots[(idx % (shots.length - 1)) + 1]
  }
  return shots[0] || posterImage.value
}

const hasRichBbcode = computed(() => {
  const desc = titleGroupAndAssociatedData.value?.title_group.description ?? ''
  return /\[(b|i|u|url|quote|img|list|\*)/i.test(desc)
})

const cleanSynopsis = computed(() => {
  const desc = (titleGroupAndAssociatedData.value?.title_group.description ?? '').trim()
  return desc || (pt.value ? 'Sinopse ainda não informada para este título.' : 'No synopsis available for this title yet.')
})

const studioLabel = computed(() => {
  const data = titleGroupAndAssociatedData.value
  if (!data) return '—'
  if (data.affiliated_artists.length > 0) {
    return data.affiliated_artists.map((a) => a.artist.name).join(', ')
  }
  if (data.affiliated_entities.length > 0) {
    return data.affiliated_entities.map((e) => e.entity.name).join(', ')
  }
  if (animeMetadata.value?.studio_name?.trim()) {
    return animeMetadata.value.studio_name.trim()
  }
  const tagline = data.title_group.tagline ?? ''
  if (tagline.includes('·')) {
    const tail = tagline.split('·').at(-1)?.trim()
    if (tail && !tail.startsWith('★')) return tail
  }
  return 'Arcadia Curadoria'
})

const formatKindLabel = computed(() => {
  const kind = detectedAnimeFormat.value
  if (kind === 'Movie') return pt.value ? 'Filme' : 'Movie'
  if (kind === 'Special') return pt.value ? 'Especial' : 'Special'
  if (kind === 'OVA') return 'OVA'
  if (kind === 'ONA') return 'ONA'
  const ct = titleGroupAndAssociatedData.value?.title_group.content_type
  if (ct === 'movie') return pt.value ? 'Filme' : 'Movie'
  if (ct === 'tv_show') return 'TV'
  if (ct === 'music') return pt.value ? 'Áudio' : 'Music'
  if (ct === 'book') return pt.value ? 'Livro' : 'Book'
  return 'TV'
})

const resolvedExternalLinks = computed(() => {
  const out: Array<{ label: string; href: string }> = []
  const seen = new Set<string>()
  const add = (label: string, href: string) => {
    if (!seen.has(label)) {
      seen.add(label)
      out.push({ label, href })
    }
  }
  for (const raw of titleGroupAndAssociatedData.value?.title_group.external_links ?? []) {
    const low = raw.toLowerCase()
    if (low.includes('anidb.net')) add('AniDB', raw)
    else if (low.includes('anilist.co')) add('AniList', raw)
    else if (low.includes('myanimelist.net')) add('MyAnimeList', raw)
    else if (low.includes('thetvdb.com')) add('TVDB', raw)
    else if (low.includes('themoviedb.org')) add('TMDB', raw)
    else if (low.includes('imdb.com')) add('IMDb', raw)
  }
  const anidbId = animeMetadata.value?.anidb_id || nzbReleases.value.find((r) => r.anidb_id)?.anidb_id
  if (anidbId) add('AniDB', `https://anidb.net/anime/${anidbId}`)
  const anilistId = animeMetadata.value?.anilist_id || nzbReleases.value.find((r) => r.anilist_id)?.anilist_id
  if (anilistId) add('AniList', `https://anilist.co/anime/${anilistId}`)
  const malId = animeMetadata.value?.mal_id || nzbReleases.value.find((r) => r.mal_id)?.mal_id
  if (malId) add('MyAnimeList', `https://myanimelist.net/anime/${malId}`)
  const tvdbId = animeMetadata.value?.tvdb_id || nzbReleases.value.find((r) => r.tvdb_id)?.tvdb_id
  if (tvdbId) add('TVDB', `https://thetvdb.com/dereferrer/series/${tvdbId}`)
  const tmdbId = animeMetadata.value?.tmdb_id || nzbReleases.value.find((r) => r.tmdb_id)?.tmdb_id
  if (tmdbId) {
    const isMovie = detectedAnimeFormat.value === 'Movie'
    const path = tmdbId.includes('/') ? tmdbId : `${isMovie ? 'movie' : 'tv'}/${tmdbId}`
    add('TMDB', `https://www.themoviedb.org/${path}`)
  }
  const imdbId = animeMetadata.value?.imdb_id || nzbReleases.value.find((r) => r.imdb_id)?.imdb_id
  if (imdbId) add('IMDb', `https://www.imdb.com/title/${imdbId}`)

  const order = ['AniDB', 'AniList', 'MyAnimeList', 'TVDB', 'TMDB', 'IMDb']
  return out.sort((a, b) => order.indexOf(a.label) - order.indexOf(b.label))
})

function formatSourceLabel(src: string | null): string {
  if (!src) return 'WEB-DL'
  const low = src.toLowerCase()
  if (low.includes('blu')) return 'Blu-ray'
  if (low.includes('web-dl') || low === 'webdl' || low === 'web') return 'WEB-DL'
  if (low.includes('webrip')) return 'WEBRip'
  if (low.includes('hdtv')) return 'HDTV'
  return src
}

function formatCodecLabel(codec: string | null): string {
  if (!codec) return 'HEVC'
  const up = codec.toUpperCase()
  if (up.includes('265') || up.includes('HEVC')) return 'HEVC'
  if (up.includes('264') || up.includes('AVC')) return 'AVC'
  if (up.includes('AV1')) return 'AV1'
  return up
}

function formatVideoSpec(rel: NzbReleaseSummary): string {
  return `${rel.resolution || '1080p'} ${formatCodecLabel(rel.video_codec)}`
}

function formatAudioSpec(rel: NzbReleaseSummary): string {
  if (rel.dual_audio) return 'Dual (JPN/PT-BR)'
  if (rel.multi_audio) return 'Multi'
  if (rel.languages.some((l) => l.toLowerCase().includes('pt'))) return 'PT-BR'
  if (rel.languages.some((l) => l.toLowerCase().includes('ja') || l.toLowerCase().includes('jpn'))) return 'JPN'
  return 'JPN'
}

function formatSubtitleSpec(rel: NzbReleaseSummary): string {
  if (rel.subtitle_languages.length > 0) {
    return rel.subtitle_languages.map((s) => s.toUpperCase()).join('/')
  }
  if (rel.languages.some((l) => l.toLowerCase().includes('pt'))) return 'PT-BR'
  return 'PT-BR'
}

function formatSizePt(bytes: number): string {
  if (bytes <= 0) return '0 MiB'
  const gib = bytes / (1024 * 1024 * 1024)
  if (gib >= 0.95) {
    const str = gib.toFixed(2)
    return `${pt.value ? str.replace('.', ',') : str} GiB`
  }
  const mib = bytes / (1024 * 1024)
  const str = mib.toFixed(1)
  return `${pt.value ? str.replace('.', ',') : str} MiB`
}

function formatPackBaseTitle(rel: NzbReleaseSummary, sourceLabel: string): string {
  const yr = releaseYearLabel.value !== '—' ? ` (${releaseYearLabel.value})` : ''
  const seasonCap = seasonLabel.value.replace('temporada', 'Temporada')
  if (titleGroupAndAssociatedData.value?.title_group.content_type === 'movie') {
    return `${shortTitle.value}${yr} [${sourceLabel}]`
  }
  return `${shortTitle.value} — ${seasonCap}${yr} [${sourceLabel}]`
}

function formatPackSpecString(rel: NzbReleaseSummary): string {
  const res = rel.resolution || '1080p'
  const codec = formatCodecLabel(rel.video_codec)
  const audio = rel.dual_audio ? (pt.value ? 'Dual Áudio' : 'Dual Audio') : rel.multi_audio ? 'Multi' : pt.value ? 'Japonês' : 'Japanese'
  const subs = formatSubtitleSpec(rel)
  return `${res} / ${codec} / ${audio} / ${subs}`
}

const seasonPackGroups = computed(() => {
  const basePool = titleGroupAndAssociatedData.value?.title_group.content_type === 'movie' ? nzbReleases.value : nzbReleases.value.filter((r) => r.is_batch)
  const activePackSeason = packSeasonFilter.value ?? (!isEpisodesView.value ? selectedSeason.value : null)
  const pool = activePackSeason !== null ? basePool.filter((r) => (r.season ?? 1) === activePackSeason) : basePool
  const buckets = new Map<string, NzbReleaseSummary[]>()
  for (const r of pool) {
    const label = formatSourceLabel(r.source)
    const arr = buckets.get(label) ?? []
    arr.push(r)
    buckets.set(label, arr)
  }

  const order = ['Blu-ray', 'WEB-DL', 'WEBRip', 'HDTV']
  const keys = Array.from(buckets.keys()).sort((a, b) => {
    const ia = order.indexOf(a)
    const ib = order.indexOf(b)
    return (ia === -1 ? 99 : ia) - (ib === -1 ? 99 : ib)
  })

  return keys.map((label) => ({
    sourceKey: label,
    label,
    icon: label === 'Blu-ray' ? 'pi pi-play-circle' : 'pi pi-cloud-download',
    items: buckets.get(label) ?? [],
  }))
})

function extractEpisodeTitle(rel: NzbReleaseSummary, epNum: number): string {
  const apiEpTitle = animeMetadata.value?.episode_titles?.[String(epNum)]
  if (apiEpTitle && apiEpTitle.trim()) return apiEpTitle.trim()
  const known = FICTIONAL_EPISODE_TITLES[shortTitle.value.toLowerCase()]?.[epNum]
  if (known) return known
  const m = rel.release_name.match(/S\d{1,2}E\d{1,3}[.\s_-]+([A-Za-zÀ-ÿ0-9 ]{4,40}?)(?:\.|\[|1080p|720p|2160p)/i)
  if (m?.[1]) {
    const candidate = m[1].replace(/[._]+/g, ' ').trim()
    if (!/^(WEB|BluRay|HEVC|AVC|Dual|x265|x264)/i.test(candidate)) return candidate
  }
  return ''
}

const allEpisodeGroups = computed<EpisodeGroupCard[]>(() => {
  const epMap = new Map<number, NzbReleaseSummary[]>()
  for (const r of nzbReleases.value) {
    const epNum = r.episode ?? r.absolute_episode
    if (epNum !== null && !r.is_batch) {
      const arr = epMap.get(epNum) ?? []
      arr.push(r)
      epMap.set(epNum, arr)
    }
  }
  return Array.from(epMap.entries())
    .sort((a, b) => a[0] - b[0])
    .map(([number, releases]) => ({
      number,
      title: extractEpisodeTitle(releases[0], number),
      releases,
    }))
})

const episodeGroups = computed<EpisodeGroupCard[]>(() => {
  const seasonFilter = selectedSeason.value
  const epFilter = selectedEpisode.value
  if (seasonFilter === null && epFilter === null) {
    return allEpisodeGroups.value
  }
  const epMap = new Map<number, NzbReleaseSummary[]>()
  for (const r of nzbReleases.value) {
    if (r.is_batch) continue
    const epNum = r.episode ?? r.absolute_episode
    if (epNum === null) continue
    if (seasonFilter !== null && (r.season ?? 1) !== seasonFilter) continue
    if (epFilter !== null && r.episode !== epFilter && r.absolute_episode !== epFilter) continue
    const arr = epMap.get(epNum) ?? []
    arr.push(r)
    epMap.set(epNum, arr)
  }
  return Array.from(epMap.entries())
    .sort((a, b) => a[0] - b[0])
    .map(([number, releases]) => ({
      number,
      title: extractEpisodeTitle(releases[0], number),
      releases,
    }))
})

const episodeSwitchCount = computed(() => allEpisodeGroups.value.length)

import { readQuality, saveQuality } from '@/services/animeFeed'
import { canonical, decodeRules, encodeRules, rankEpisodes } from '@/services/discovery'
const preference = ref<string[]>([])
const alternatives = ref<string[][]>([])
const rules = computed(() => [preference.value, ...alternatives.value])
const encoded = computed(() => encodeRules(rules.value))
const tooLong = computed(() => Array.from(encoded.value).length > 128)
const edited = ref(false)
function addAlternative() {
  alternatives.value.push([])
  changeQuality()
}
function moveUpQuality(index: number) {
  const rows = rules.value.slice()
  const previous = rows[index]
  rows[index] = rows[index + 1]
  rows[index + 1] = previous
  preference.value = rows[0]
  alternatives.value = rows.slice(1)
  changeQuality()
}
function removeAlternative(index: number) {
  alternatives.value.splice(index, 1)
  changeQuality()
}
const savingQuality = ref(false),
  qualityMessage = ref('')
watch(
  () => userStore.id,
  (id) => {
    preference.value = []
    alternatives.value = []
    edited.value = false
    qualityMessage.value = ''
    if (!id) return
    readQuality()
      .then((value) => {
        if (userStore.id === id && !edited.value) {
          const [first, ...rest] = decodeRules(value)
          preference.value = first
          alternatives.value = rest
          if (first.length) selectedReleaseIds.value = []
        }
      })
      .catch(() => {
        qualityMessage.value = pt.value ? 'Preferência indisponível' : 'Preference unavailable'
      })
  },
  { immediate: true },
)
function changeQuality() {
  edited.value = true
  selectedReleaseIds.value = []
  qualityMessage.value = ''
}
function resetQuality() {
  changeQuality()
  alternatives.value = []
  preference.value = []
}
function persistQuality() {
  savingQuality.value = true
  saveQuality(encoded.value)
    .then(() => {
      qualityMessage.value = pt.value ? 'Preferência salva na conta.' : 'Saved to account.'
    })
    .catch(() => {
      qualityMessage.value = pt.value ? 'Falha ao salvar. Tente novamente.' : 'Could not save.'
    })
    .finally(() => {
      savingQuality.value = false
    })
}

function traits(r: NzbReleaseSummary) {
  return [r.release_group, r.source && canonical(r.source), r.resolution, r.video_codec && canonical(r.video_codec), r.dual_audio ? 'Dual' : null].filter(
    (x): x is string => Boolean(x),
  )
}
const versionOptions = computed(() => Array.from(new Set(episodeGroups.value.flatMap((ep) => ep.releases.flatMap(traits)))))
const ranked = computed(() => rankEpisodes(episodeGroups.value, rules.value, traits))
const matched = computed(() => ranked.value.map((entry) => entry.id))
const incompleteRules = computed(() => alternatives.value.length > 0 && rules.value.some((rule) => !rule.length))
function chooseVersions() {
  selectedReleaseIds.value = [...matched.value]
}
const selectedTotalBytes = computed(() =>
  nzbReleases.value.filter((r) => selectedReleaseIds.value.includes(r.id)).reduce((sum, r) => sum + r.total_size_bytes, 0),
)

const primarySabTarget = computed(() => pushTargets.value.find((p) => p.kind === 'sabnzbd') ?? pushTargets.value[0] ?? null)

const sabButtonLabel = computed(() => {
  if (primarySabTarget.value && primarySabTarget.value.kind !== 'sabnzbd') {
    return pt.value ? `Enviar ao ${primarySabTarget.value.display_name}` : `Send to ${primarySabTarget.value.display_name}`
  }
  return pt.value ? 'Enviar ao SABnzbd' : 'Send to SABnzbd'
})

function toggleEpisodeExpand(epNumber: number) {
  if (expandedEpisodes.value.includes(epNumber)) {
    expandedEpisodes.value = expandedEpisodes.value.filter((n) => n !== epNumber)
  } else {
    expandedEpisodes.value = [...expandedEpisodes.value, epNumber]
  }
}

function toggleReleaseSelection(releaseId: number) {
  if (selectedReleaseIds.value.includes(releaseId)) {
    selectedReleaseIds.value = selectedReleaseIds.value.filter((id) => id !== releaseId)
  } else {
    selectedReleaseIds.value = [...selectedReleaseIds.value, releaseId]
  }
}

function onDownloadSingle(rel: NzbReleaseSummary) {
  downloadNzbFile(rel.id, rel.release_name).catch((err) => {
    showToast(t('general.error'), err instanceof Error ? err.message : t('general.error'), 'error', 3500)
  })
}

function downloadSelectedNzbs() {
  const chosen = nzbReleases.value.filter((r) => selectedReleaseIds.value.includes(r.id))
  if (chosen.length === 0) return
  downloadingBatch.value = true
  let chain = Promise.resolve()
  for (const rel of chosen) {
    chain = chain.then(() => downloadNzbFile(rel.id, rel.release_name))
  }
  chain
    .then(() => {
      showToast('NZB', pt.value ? `${chosen.length} arquivo(s) NZB baixado(s).` : `${chosen.length} NZB file(s) downloaded.`, 'success', 2500)
    })
    .catch((err) => {
      showToast(t('general.error'), err instanceof Error ? err.message : t('general.error'), 'error', 3500)
    })
    .finally(() => {
      downloadingBatch.value = false
    })
}

function pushSelectedToSabnzbd() {
  const chosen = nzbReleases.value.filter((r) => selectedReleaseIds.value.includes(r.id))
  if (chosen.length === 0) return
  const target = primarySabTarget.value
  if (!target) {
    showToast(
      'SABnzbd',
      pt.value
        ? 'Configure um destino SABnzbd/NZBGet ativo em Integrações para envio direto.'
        : 'Configure an active SABnzbd/NZBGet target in Integrations first.',
      'info',
      3500,
    )
    if (userStore.permissions.includes('use_maintenance_tools')) {
      router.push('/nzb/integrations')
    }
    return
  }
  pushingSab.value = true
  Promise.all(chosen.map((rel) => pushNzbToIntegration(rel.id, target.id)))
    .then(() => {
      showToast(
        target.display_name,
        pt.value ? `${chosen.length} NZB(s) enviado(s) ao ${target.display_name}.` : `${chosen.length} NZB(s) sent to ${target.display_name}.`,
        'success',
        3000,
      )
    })
    .catch((err) => {
      showToast(t('general.error'), err instanceof Error ? err.message : t('general.error'), 'error', 4000)
    })
    .finally(() => {
      pushingSab.value = false
    })
}

const commentEdited = (editedComment: EditedTitleGroupComment, commentId: number) => {
  if (!titleGroupAndAssociatedData.value) return
  const index = titleGroupAndAssociatedData.value.title_group_comments.findIndex((comment) => comment.id === commentId)
  if (index !== -1) {
    titleGroupAndAssociatedData.value.title_group_comments[index] = { ...titleGroupAndAssociatedData.value.title_group_comments[index], ...editedComment }
    showToast('', t('title_group.comment_edited_success'), 'success', 2000)
  }
}

const onCollagesAdded = (addedTo: TitleGroupCollage[]) => {
  addCollagesDialogVisible.value = false
  titleGroupAndAssociatedData.value!.collages.push(...addedTo)
}

const titleGroupIdToCheckForMissingAttributes = ref<number | null>(null)
const missingAttributesDialogVisible = ref(false)
const torrentMissingAttributes = computed(() => {
  for (const editionGroup of titleGroupAndAssociatedData.value?.edition_groups ?? []) {
    const torrent = editionGroup.torrents.find(
      (torrent) => (torrent.created_by?.id === userStore.id || userStore.permissions.includes('edit_torrent')) && isTorrentMissingAttributes(torrent),
    )
    if (torrent) return { torrent, editionGroupDetails: editionGroup.details }
  }
  return undefined
})
const refreshAndCompleteMissingAttributes = () => {
  titleGroupIdToCheckForMissingAttributes.value = parseInt(route.params.id.toString())
  fetchTitleGroup()
}

function mergeReleasesDeduplicated(items: NzbReleaseSummary[]) {
  if (items.length === 0) return
  const map = new Map<number, NzbReleaseSummary>()
  for (const r of nzbReleases.value) map.set(r.id, r)
  for (const r of items) map.set(r.id, r)
  nzbReleases.value = Array.from(map.values())
}

function fetchTargetedEpisodeReleases(season: number, episode: number) {
  const tgId = parseInt(route.params.id.toString())
  if (!completeness.value || completeness.value.total_loaded_releases <= nzbReleases.value.length) {
    return
  }
  searchNzbReleases({ title_group_id: tgId, season, episode, limit: 100 })
    .then((res) => {
      if (parseInt(route.params.id.toString()) === tgId) {
        mergeReleasesDeduplicated(res.items)
        if (episodeGroups.value.some((ep) => ep.number === episode) && !expandedEpisodes.value.includes(episode)) {
          expandedEpisodes.value = [episode]
        }
      }
    })
    .catch(() => {})
}

function loadCompleteness(id: number) {
  getTitleGroupCompleteness(id)
    .then((data) => {
      if (parseInt(route.params.id.toString()) === id) {
        completeness.value = data
      }
    })
    .catch(() => {
      if (parseInt(route.params.id.toString()) === id) {
        completeness.value = null
      }
    })
}

function buildQuery(overrides: Record<string, string | undefined>) {
  const next: Record<string, string | null | Array<string | null>> = { ...route.query }
  for (const [k, v] of Object.entries(overrides)) {
    if (v === undefined) delete next[k]
    else next[k] = v
  }
  return next
}

function onSelectSeason(season: number) {
  router.push({
    path: route.path,
    query: buildQuery({ view: 'episodes', season: String(season), episode: undefined, pack_season: undefined }),
  })
}

function onSelectEpisode(payload: { season: number; episode: number }) {
  fetchTargetedEpisodeReleases(payload.season, payload.episode)
  router
    .push({
      path: route.path,
      query: buildQuery({
        view: 'episodes',
        season: String(payload.season),
        episode: String(payload.episode),
        pack_season: undefined,
      }),
    })
    .then(() => {
      expandedEpisodes.value = [payload.episode]
    })
}

function onSelectSeasonPack(season: number) {
  router
    .push({
      path: route.path,
      query: buildQuery({ pack_season: String(season), view: undefined, season: undefined, episode: undefined }),
    })
    .then(() => {
      packHighlightActive.value = true
      nextTick().then(() => {
        document.getElementById('season-packs-section')?.scrollIntoView({ behavior: 'smooth', block: 'start' })
      })
      window.setTimeout(() => {
        packHighlightActive.value = false
      }, 2200)
    })
}

function onRequestMissing(payload: { season: number; episode: number }) {
  populateTitleGroupStore()
  const tgId = titleGroupAndAssociatedData.value?.title_group.id ?? parseInt(route.params.id.toString())
  router.push({
    path: '/requests/new',
    query: {
      title_group_id: String(tgId),
      season: String(payload.season),
      episode: String(payload.episode),
    },
  })
}

function onClearCompletenessFilter() {
  router.push({
    path: route.path,
    query: buildQuery({ season: undefined, episode: undefined, pack_season: undefined }),
  })
}

const fetchTitleGroup = () => {
  const id = parseInt(route.params.id.toString())
  animeMetadata.value = null
  completeness.value = null
  loadCompleteness(id)
  getTitleAnimeMetadata(id)
    .then((meta) => {
      if (parseInt(route.params.id.toString()) === id) {
        animeMetadata.value = meta
      }
    })
    .catch(() => {})
  listNzbPushTargets()
    .then((targets) => {
      pushTargets.value = targets
    })
    .catch(() => {})

  const available: NzbReleaseSummary[] = []
  function fetchPage(offset: number): Promise<{ items: NzbReleaseSummary[] }> {
    return searchNzbReleases({ title_group_id: id, status: 'approved', limit: 100, offset }).then((res) => {
      available.push(...res.items)
      if (res.items.length && available.length < res.total && Number(route.params.id) === id) return fetchPage(available.length)
      return { items: available }
    })
  }
  fetchPage(0)
    .then((res) => {
      if (parseInt(route.params.id.toString()) === id) {
        nzbReleases.value = res.items
        const eps = episodeGroups.value
        if (selectedEpisode.value !== null && eps.some((ep) => ep.number === selectedEpisode.value)) {
          expandedEpisodes.value = [selectedEpisode.value]
        } else if (eps.length > 0) {
          expandedEpisodes.value = [eps[0].number]
          selectedReleaseIds.value = !preference.value.length && eps[0].releases[0] ? [eps[0].releases[0].id] : []
        } else {
          expandedEpisodes.value = []
          selectedReleaseIds.value = []
        }
      }
    })
    .catch(() => {
      if (parseInt(route.params.id.toString()) === id) {
        nzbReleases.value = []
      }
    })
  getTitleGroup(id).then((data) => {
    titleGroupAndAssociatedData.value = data
    missingAttributesDialogVisible.value = titleGroupIdToCheckForMissingAttributes.value === data.title_group.id && torrentMissingAttributes.value !== undefined

    const torrents = data.edition_groups.flatMap((editionGroup) => editionGroup.torrents)
    const torrentsHaveAttribute = (attribute: string) => torrents.some((torrent) => attribute in torrent.media)

    const audioCodecInSortingOptions = selectableSortingOptions.includes('audio_codec')
    const torrentsHaveAudioCodec = torrentsHaveAttribute('audio_codec')
    if (torrentsHaveAudioCodec && !audioCodecInSortingOptions) selectableSortingOptions.unshift('audio_codec')
    else if (!torrentsHaveAudioCodec && audioCodecInSortingOptions) selectableSortingOptions.splice(selectableSortingOptions.indexOf('audio_codec'), 1)

    const resolutionInSortingOptions = selectableSortingOptions.includes('video_resolution')
    const torrentsHaveResolution = torrentsHaveAttribute('video_resolution')
    if (torrentsHaveResolution && !resolutionInSortingOptions) selectableSortingOptions.unshift('video_resolution')
    else if (!torrentsHaveResolution && resolutionInSortingOptions) selectableSortingOptions.splice(selectableSortingOptions.indexOf('video_resolution'), 1)
    if (!selectableSortingOptions.includes(sortBy.value)) sortBy.value = 'edition'

    document.title = titleGroupAndAssociatedData.value.series
      ? `${titleGroupAndAssociatedData.value.title_group.name} (${titleGroupAndAssociatedData.value.series.name}) - ${siteName}`
      : `${titleGroupAndAssociatedData.value.title_group.name} - ${siteName}`

    populateTitleGroupStore()
  })
}

onBeforeRouteLeave((to, _from, next) => {
  if (to.name !== 'UploadTorrent' && to.path !== '/nzb/upload' && to.name !== 'NewTorrentRequest') {
    titleGroupStore.$reset()
    useEditionGroupStore().$reset()
  }
  next()
})

const populateTitleGroupStore = () => {
  if (titleGroupAndAssociatedData.value) {
    titleGroupStore.id = titleGroupAndAssociatedData.value.title_group.id
    titleGroupStore.original_release_date = titleGroupAndAssociatedData.value.title_group.original_release_date
    titleGroupStore.original_release_date_only_year_known = titleGroupAndAssociatedData.value.title_group.original_release_date_only_year_known
    titleGroupStore.name = titleGroupAndAssociatedData.value.title_group.name
    titleGroupStore.edition_groups = titleGroupAndAssociatedData.value.edition_groups
    titleGroupStore.content_type = titleGroupAndAssociatedData.value.title_group.content_type
  }
}

const uploadTorrent = () => {
  populateTitleGroupStore()
  router.push({ path: '/nzb/upload' })
}

const onNzbDeleted = (nzbId: number) => {
  nzbReleases.value = nzbReleases.value.filter((r) => r.id !== nzbId)
  selectedReleaseIds.value = selectedReleaseIds.value.filter((id) => id !== nzbId)
  loadCompleteness(parseInt(route.params.id.toString()))
}

const requestTorrent = () => {
  router.push({ path: '/requests/new' })
}

const toggleTorrentSubscription = () => {
  const titleGroupData = titleGroupAndAssociatedData.value
  if (titleGroupData) {
    togglingTorrentSubscription.value = true
    const titleGroupId = parseInt(route.params.id.toString())
    ;(titleGroupData.is_subscribed_to_torrents ? removeTitleGroupTorrentsSubscription(titleGroupId) : createTitleGroupTorrentsSubscription(titleGroupId))
      .then(() => {
        titleGroupData.is_subscribed_to_torrents = !titleGroupData.is_subscribed_to_torrents
        showToast(
          'Success',
          t(`title_group.${titleGroupData.is_subscribed_to_torrents ? 'subscription_successful' : 'unsubscription_successful'}`),
          'success',
          3000,
        )
      })
      .finally(() => {
        togglingTorrentSubscription.value = false
      })
  }
}
const toggleCommentSubscription = () => {
  const titleGroupData = titleGroupAndAssociatedData.value
  if (titleGroupData) {
    togglingCommentSubscription.value = true
    const titleGroupId = parseInt(route.params.id.toString())
    ;(titleGroupData.is_subscribed_to_comments ? removeTitleGroupCommentsSubscription(titleGroupId) : createTitleGroupCommentsSubscription(titleGroupId))
      .then(() => {
        titleGroupData.is_subscribed_to_comments = !titleGroupData.is_subscribed_to_comments
        showToast(
          'Success',
          t(`title_group.${titleGroupData.is_subscribed_to_comments ? 'subscription_successful' : 'unsubscription_successful'}`),
          'success',
          3000,
        )
      })
      .finally(() => {
        togglingCommentSubscription.value = false
      })
  }
}

const newComment = (comment: TitleGroupCommentHierarchy) => {
  titleGroupAndAssociatedData.value?.title_group_comments.push(comment)
}

const commentDeleted = (commentId: number) => {
  if (!titleGroupAndAssociatedData.value) return
  titleGroupAndAssociatedData.value.title_group_comments = titleGroupAndAssociatedData.value.title_group_comments.filter((comment) => comment.id !== commentId)
}

const updateUserRating = (userId: number, oldRating: number | null, newRating: number | null) => {
  if (!titleGroupAndAssociatedData.value) return
  const titleGroup = titleGroupAndAssociatedData.value.title_group
  const ratingSum = (titleGroup.user_rating_average ?? 0) * titleGroup.user_rating_count - (oldRating ?? 0) + (newRating ?? 0)
  titleGroup.user_rating_count += Number(newRating !== null) - Number(oldRating !== null)
  titleGroup.user_rating_average = titleGroup.user_rating_count === 0 ? null : ratingSum / titleGroup.user_rating_count
  titleGroupAndAssociatedData.value.title_group_comments
    .filter((comment) => comment.created_by.id === userId)
    .forEach((comment) => (comment.author_rating = newRating))
}

const ownRatingSaved = (rating: TitleGroupRating) => {
  if (!titleGroupAndAssociatedData.value) return
  updateUserRating(rating.user_id, titleGroupAndAssociatedData.value.own_rating?.rating ?? null, rating.rating)
  titleGroupAndAssociatedData.value.own_rating = rating
}

const ratingDeleted = (rating: TitleGroupRatingHierarchy) => {
  if (!titleGroupAndAssociatedData.value) return
  updateUserRating(rating.created_by.id, rating.rating, null)
  if (rating.created_by.id === userStore.id) titleGroupAndAssociatedData.value.own_rating = null
}

const affiliatedArtistsEdited = (newAffiliatedArtists: AffiliatedArtistHierarchy[], removedAffiliatedArtistsIds: number[]) => {
  if (titleGroupAndAssociatedData.value) {
    titleGroupAndAssociatedData.value.affiliated_artists = titleGroupAndAssociatedData.value.affiliated_artists.filter((aa: AffiliatedArtistHierarchy) => {
      return !removedAffiliatedArtistsIds.includes(aa.id)
    })
    titleGroupAndAssociatedData.value.affiliated_artists = titleGroupAndAssociatedData.value.affiliated_artists.concat(newAffiliatedArtists)
  }
  editAffiliatedArtistsDialogVisible.value = false
}

const titleGroupEdited = (updatedTitleGroup: TitleGroup) => {
  const contentTypeChanged = titleGroupAndAssociatedData.value?.title_group.content_type !== updatedTitleGroup.content_type
  if (titleGroupAndAssociatedData.value) {
    titleGroupAndAssociatedData.value.title_group = { ...titleGroupAndAssociatedData.value.title_group, ...updatedTitleGroup }
  }
  editTitleGroupDialogVisible.value = false
  if (contentTypeChanged) {
    refreshAndCompleteMissingAttributes()
  }
}

const editionGroupDeleted = (editionGroupId: number) => {
  if (titleGroupAndAssociatedData.value) {
    titleGroupAndAssociatedData.value.edition_groups = titleGroupAndAssociatedData.value.edition_groups.filter((eg) => eg.id !== editionGroupId)
  }
}

const titleGroupDeleted = () => {
  deleteTitleGroupDialogVisible.value = false
  router.push({ path: '/' })
}

const titleGroupBookmarked = (bookmark: TitleGroupBookmark) => {
  if (titleGroupAndAssociatedData.value) {
    titleGroupAndAssociatedData.value.bookmark_id = bookmark.id
  }
  bookmarkDialogVisible.value = false
  showToast('', t('title_group.bookmarked_successfully'), 'success', 2000)
}

const removeBookmark = (bookmarkId: number) => {
  removingBookmark.value = true
  removeTitleGroupBookmark(bookmarkId)
    .then(() => {
      if (titleGroupAndAssociatedData.value) {
        titleGroupAndAssociatedData.value.bookmark_id = null
      }
      showToast('', t('title_group.unbookmarked_successfully'), 'success', 2000)
    })
    .finally(() => {
      removingBookmark.value = false
    })
}

const similarTitleTooltip = (similar: SimilarTitleGroupLite) => {
  let tooltip = similar.name
  if (similar.original_release_date) {
    tooltip += ` (${similar.original_release_date.substring(0, 4)})`
  }
  if (similar.note) {
    tooltip += `\n\n${t('collage.note')}: ${similar.note}`
  }
  return tooltip
}

const similarTitleLinked = (similar: SimilarTitleGroupLite) => {
  titleGroupAndAssociatedData.value?.similar_title_groups.push(similar)
}

const unlinkSimilarTitle = (similarId: number) => {
  if (!titleGroupAndAssociatedData.value) return
  const titleGroupId = titleGroupAndAssociatedData.value.title_group.id
  unlinkSimilarTitleGroups({ group_1: titleGroupId, group_2: similarId, note: null }).then(() => {
    if (!titleGroupAndAssociatedData.value) return
    titleGroupAndAssociatedData.value.similar_title_groups = titleGroupAndAssociatedData.value.similar_title_groups.filter((s) => s.id !== similarId)
    showToast('Success', t('title_group.similar_title_unlinked'), 'success', 4000)
  })
}

const titleGroupMerged = (targetId: number) => {
  mergeTitleGroupDialogVisible.value = false
  titleGroupIdToCheckForMissingAttributes.value = targetId
  router.push({ path: `/title-group/${targetId}` })
}

watch(
  () => [route.query.season, route.query.episode],
  () => {
    const s = selectedSeason.value
    const e = selectedEpisode.value
    if (s !== null && e !== null) {
      fetchTargetedEpisodeReleases(s, e)
      if (!expandedEpisodes.value.includes(e)) {
        expandedEpisodes.value = [e]
      }
    }
  },
)

watch(() => route.params.id, fetchTitleGroup, { immediate: true })
</script>

<style scoped>
/* PRINT 5 — OVERVIEW */
.overview-grid {
  display: grid;
  grid-template-columns: minmax(0, 1fr) 21.5rem;
  gap: 2rem;
  align-items: start;
}

@media (width < 992px) {
  .overview-grid {
    grid-template-columns: minmax(0, 1fr);
  }
}

.overview-title {
  margin: 0 0 1rem;
  font-size: 2.15rem;
  font-weight: 800;
  line-height: 1.15;
}

.overview-title-primary {
  color: var(--color-secondary);
}

.overview-title-rest {
  color: var(--p-text-color);
}

.overview-hero-frame {
  width: 100%;
  height: 16.5rem;
  border-radius: 0.85rem;
  overflow: hidden;
  border: 1px solid var(--color-border);
  background-color: var(--color-background-secondary);
  margin-bottom: 1.5rem;
}

.overview-hero-img {
  width: 100%;
  height: 100%;
  object-fit: cover;
  object-position: center 30%;
  display: block;
}

.overview-section {
  margin-bottom: 1rem;
  border-radius: 0.75rem;
  transition: box-shadow 0.25s ease;
}

.overview-section.is-pack-highlighted {
  box-shadow: 0 0 0 2px var(--p-amber-500);
}

.section-mint-heading {
  margin: 0 0 0.5rem;
  color: var(--color-primary);
  font-size: 1.35rem;
  font-weight: 700;
}

.synopsis-body {
  color: var(--p-text-color);
  font-size: 0.96rem;
  line-height: 1.55;
}

.overview-divider {
  border: 0;
  border-top: 1px solid var(--color-border);
  margin: 1rem 0;
}

.quick-upload-pill {
  padding: 0.35rem 0.8rem;
  border-radius: 0.45rem;
  border: 1px solid color-mix(in srgb, var(--color-primary) 50%, var(--color-border));
  background-color: color-mix(in srgb, var(--color-primary) 14%, transparent);
  color: var(--color-primary);
  font-size: 0.82rem;
  font-weight: 700;
  cursor: pointer;
}

.source-groups-stack {
  display: flex;
  flex-direction: column;
  gap: 1rem;
}

.source-group-card {
  border-radius: 0.7rem;
  overflow: hidden;
  border: 1px solid var(--color-border);
  background-color: var(--color-background-secondary);
}

.source-group-header {
  display: flex;
  align-items: center;
  gap: 0.5rem;
  padding: 0.65rem 1rem;
  background-color: color-mix(in srgb, var(--color-primary) 17%, var(--color-background-secondary));
  border-bottom: 1px solid var(--color-border);
  color: var(--color-primary);
  font-size: 1.05rem;
  font-weight: 700;
}

.pack-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 1rem;
  padding: 0.72rem 1rem;
  border-top: 1px solid var(--color-border);
}

.pack-row:first-child {
  border-top: 0;
}

@media (width < 768px) {
  .pack-row {
    flex-direction: column;
    align-items: flex-start;
    gap: 0.5rem;
  }
}

.pack-row-left {
  display: flex;
  align-items: center;
  gap: 0.5rem;
  min-width: 0;
}

.pack-folder-icon {
  color: var(--p-text-muted-color);
  flex-shrink: 0;
}

.pack-row-title-link {
  text-decoration: none;
  font-size: 0.92rem;
  line-height: 1.35;
}

.pack-base-name {
  color: var(--p-text-color);
  font-weight: 600;
  margin-right: 0.5rem;
}

.pack-spec-inline {
  color: var(--color-secondary);
  font-weight: 600;
}

.pack-row-right {
  display: flex;
  align-items: center;
  gap: 1rem;
  flex-shrink: 0;
}

.pack-size {
  color: var(--p-text-color);
  font-size: 0.9rem;
  font-weight: 600;
}

.pack-vsep {
  width: 1px;
  height: 1.1rem;
  background-color: var(--color-border);
}

.pack-nzb-btn {
  display: inline-flex;
  align-items: center;
  gap: 0.25rem;
  border: 0;
  background: transparent;
  color: var(--color-secondary);
  font-size: 0.9rem;
  font-weight: 700;
  cursor: pointer;
  padding: 0.2rem 0.35rem;
}

.pack-nzb-btn:hover {
  color: var(--color-primary);
}

.episodes-cta-wrap {
  margin-top: 1rem;
  padding-top: 0.75rem;
  border-top: 1px solid var(--color-border);
}

.episodes-cta-link {
  display: inline-flex;
  align-items: center;
  gap: 0.5rem;
  color: var(--color-secondary);
  font-size: 1rem;
  font-weight: 700;
  text-decoration: underline;
  text-underline-offset: 0.22rem;
}

.episodes-cta-link:hover {
  color: var(--color-primary);
}

.poster-meta-card {
  padding: 1rem;
  border-radius: 0.9rem;
  border: 1px solid var(--color-border);
  background-color: var(--color-background-secondary);
}

.sidebar-poster-img {
  width: 100%;
  aspect-ratio: 2 / 3;
  object-fit: cover;
  border-radius: 0.65rem;
  display: block;
  border: 1px solid var(--color-border);
}

.meta-table {
  margin: 1rem 0 0;
}

.meta-row {
  display: grid;
  grid-template-columns: 7.5rem minmax(0, 1fr);
  align-items: center;
  gap: 0.5rem;
  padding: 0.75rem 0.25rem;
  border-top: 1px solid var(--color-border);
}

.meta-row:first-child {
  border-top: 0;
}

.meta-label {
  display: inline-flex;
  align-items: center;
  gap: 0.5rem;
  color: var(--color-primary);
  font-size: 0.9rem;
  font-weight: 600;
}

.meta-value {
  margin: 0;
  color: var(--p-text-color);
  font-size: 0.92rem;
  font-weight: 600;
}

.meta-links {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 0.5rem;
}

.ext-link-chip {
  display: inline-flex;
  align-items: center;
  gap: 0.25rem;
  padding: 0.16rem 0.48rem;
  border-radius: 0.38rem;
  border: 1px solid var(--color-border);
  background-color: var(--color-background-primary);
  color: var(--color-secondary);
  font-size: 0.8rem;
  font-weight: 600;
  text-decoration: none;
  white-space: nowrap;
}

.ext-link-chip:hover {
  border-color: var(--color-primary);
  color: var(--color-primary);
}

.ext-arrow {
  font-size: 0.7rem;
}

.sidebar-quick-actions {
  display: flex;
  flex-wrap: wrap;
  gap: 0.5rem;
  padding-top: 0.85rem;
  margin-top: 0.5rem;
  border-top: 1px solid var(--color-border);
}

.sidebar-action-btn {
  flex: 1;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 0.5rem;
  padding: 0.45rem 0.65rem;
  border-radius: 0.45rem;
  border: 1px solid var(--color-border);
  background-color: var(--color-background-secondary);
  color: var(--p-text-color);
  font-size: 0.82rem;
  font-weight: 600;
  cursor: pointer;
}

.sidebar-action-btn:hover {
  border-color: var(--color-primary);
  color: var(--color-primary);
}

/* PRINT 4 — EPISODES VIEW */
.nzb-breadcrumb {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 0.5rem;
  margin-bottom: 1rem;
  font-size: 0.92rem;
  font-weight: 600;
}

.crumb-link {
  color: var(--color-secondary);
  text-decoration: none;
}

.crumb-link:hover {
  text-decoration: underline;
}

.crumb-sep {
  color: var(--p-text-muted-color);
}

.crumb-current {
  color: var(--p-text-color);
}

.episodes-layout {
  display: grid;
  grid-template-columns: 10.5rem minmax(0, 1fr) 20rem;
  gap: 1.5rem;
  align-items: start;
}

@media (width < 1200px) {
  .episodes-layout {
    grid-template-columns: minmax(0, 1fr) 19rem;
  }

  .episodes-left-poster {
    display: none;
  }
}

@media (width < 992px) {
  .episodes-layout {
    grid-template-columns: minmax(0, 1fr);
  }
}

.poster-card-img {
  width: 100%;
  aspect-ratio: 2 / 3;
  object-fit: cover;
  border-radius: 0.65rem;
  border: 1px solid var(--color-border);
  display: block;
}

.episodes-heading {
  font-size: 1.95rem;
  font-weight: 800;
  color: var(--p-text-color);
}

.back-season-link {
  color: var(--color-secondary);
  font-weight: 600;
  text-decoration: none;
}

.episode-cards-list {
  display: flex;
  flex-direction: column;
  gap: 1rem;
}

.episode-card {
  border-radius: 0.75rem;
  border: 1px solid var(--color-border);
  background-color: var(--color-background-secondary);
  overflow: hidden;
}

.episode-card-header {
  width: 100%;
  display: flex;
  align-items: center;
  gap: 1rem;
  padding: 0.75rem 1rem;
  border: 0;
  background: transparent;
  color: var(--p-text-color);
  text-align: left;
  cursor: pointer;
}

.episode-thumb {
  width: 8.5rem;
  aspect-ratio: 16 / 9;
  object-fit: cover;
  border-radius: 0.5rem;
  border: 1px solid var(--color-border);
  flex-shrink: 0;
}

@media (width < 576px) {
  .episode-thumb {
    width: 5.5rem;
  }
}

.episode-header-text {
  flex: 1;
  min-width: 0;
}

.episode-title-line {
  font-size: 1.1rem;
  font-weight: 700;
  color: var(--p-text-color);
}

.episode-versions-count {
  margin-top: 0.25rem;
  font-size: 0.85rem;
  color: var(--p-text-muted-color);
}

.chevron-open {
  color: var(--color-primary);
  font-size: 1rem;
}

.chevron-closed {
  color: var(--p-text-muted-color);
  font-size: 1rem;
}

.episode-versions-wrap {
  margin: 0 1rem 1rem;
  border-radius: 0.6rem;
  border: 1px solid var(--color-border);
  background-color: var(--color-background-secondary);
  max-inline-size: 100%;
  overflow-x: auto;
  container-type: inline-size;
}

.versions-table {
  width: 100%;
  border-collapse: separate;
  border-spacing: 0;
  font-size: 0.83rem;
}

.versions-table thead {
  position: sticky;
  inset-block-start: 0;
  z-index: 1;
  background-color: var(--color-background-secondary);
}

.versions-table th {
  padding: 0.52rem 0.48rem;
  text-align: left;
  color: var(--color-primary);
  font-weight: 700;
  border-bottom: 1px solid var(--color-border);
  white-space: nowrap;
}

.versions-table td {
  padding: 0.55rem 0.48rem;
  border-top: 1px solid var(--color-border);
  color: var(--p-text-color);
  white-space: nowrap;
  cursor: pointer;
}

.versions-table tbody tr:first-child td {
  border-top: 0;
}

.versions-table tbody tr.is-selected-row {
  background-color: color-mix(in srgb, var(--color-primary) 9%, transparent);
}

.col-check {
  width: 2.5rem;
  text-align: center;
}

.group-link {
  color: var(--color-secondary);
  font-weight: 700;
  text-decoration: none;
}

.group-link:hover {
  text-decoration: underline;
}

.icon-dl-btn {
  border: 0;
  background: transparent;
  color: var(--color-primary);
  font-size: 1rem;
  cursor: pointer;
  padding: 0.25rem;
}

.selection-sticky-card {
  position: sticky;
  top: 5rem;
  border-radius: 0.9rem;
  border: 1px solid var(--color-border);
  background-color: var(--color-background-secondary);
  overflow: hidden;
}

.selection-art {
  width: 100%;
  aspect-ratio: 16 / 10;
  object-fit: cover;
  display: block;
}

.selection-body {
  padding: 1.15rem;
}

.selection-anime-title {
  font-size: 1.2rem;
  font-weight: 700;
  color: var(--p-text-color);
}

.selection-divider {
  border: 0;
  border-top: 1px solid var(--color-border);
  margin: 1rem 0;
}

.selection-count-row {
  display: flex;
  align-items: center;
  gap: 0.5rem;
  color: var(--p-text-color);
  font-size: 0.95rem;
  font-weight: 600;
  margin-bottom: 0.5rem;
}

.selection-size-note {
  color: var(--p-text-muted-color);
  font-size: 0.82rem;
  margin-bottom: 1rem;
}

.btn-mint-full {
  width: 100%;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 0.5rem;
  padding: 0.72rem 1rem;
  border-radius: 0.55rem;
  border: 1px solid var(--color-primary);
  background-color: var(--color-primary);
  color: var(--p-primary-contrast-color);
  font-size: 0.95rem;
  font-weight: 700;
  cursor: pointer;
  margin-top: 0.5rem;
}

.btn-mint-full:disabled,
.btn-sab-full:disabled {
  opacity: 0.45;
  cursor: not-allowed;
}

.btn-sab-full {
  width: 100%;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 0.5rem;
  padding: 0.7rem 1rem;
  border-radius: 0.55rem;
  border: 1px solid color-mix(in srgb, var(--color-primary) 55%, var(--color-border));
  background-color: var(--color-background-secondary);
  color: var(--p-text-color);
  font-size: 0.95rem;
  font-weight: 700;
  cursor: pointer;
  margin-top: 0.5rem;
}

.btn-sab-full:hover:not(:disabled) {
  border-color: var(--color-primary);
  color: var(--color-primary);
}

.empty-episodes-box {
  padding: 2rem;
  border-radius: 0.75rem;
  border: 1px solid var(--color-border);
  background-color: var(--color-background-secondary);
  color: var(--p-text-muted-color);
}

.inline-upload-link {
  display: inline-block;
  margin-top: 0.5rem;
  color: var(--color-primary);
  font-weight: 700;
}

.sr-only {
  position: absolute;
  width: 1px;
  height: 1px;
  overflow: hidden;
  clip-path: inset(50%);
}

/* LEGACY STYLES */
.actions {
  display: flex;
  justify-content: space-between;
  align-items: center;
  margin-bottom: 0.25rem;
}
.actions i {
  margin: 0 0.5rem;
  color: var(--p-text-color);
  cursor: pointer;
}
.actions i.slashed {
  position: relative;
}
.actions i.slashed::after {
  content: '';
  position: absolute;
  top: 50%;
  left: -15%;
  width: 130%;
  height: 2px;
  background-color: var(--p-text-color);
  transform: rotate(-45deg);
}
.icon-letter {
  margin-left: -0.5rem;
  font-size: 0.8em;
}
.similar-titles .pi-plus {
  cursor: pointer;
  color: var(--p-text-color);
}
.similar-titles-list {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: center;
  gap: 1rem;
}
.similar-title {
  position: relative;
  width: 100px;
}
.similar-title-cover {
  width: 100px;
}
.unlink-icon {
  position: absolute;
  top: 3px;
  right: 3px;
  cursor: pointer;
  color: var(--p-text-color);
}
.title-group-description {
  margin-top: 0.5rem;
  margin-bottom: 1.5rem;
}
.edition-description {
  margin-top: 1rem;
}
.edition-description .edition-group-slug {
  color: var(--color-primary);
  margin-bottom: 0.25rem;
}
.quality-list {
  border: 1px solid var(--p-surface-700);
  border-radius: 0.8rem;
  padding: 1rem;
  display: flex;
  gap: 1rem;
  flex-wrap: wrap;
  align-items: center;
  width: 100%;
  min-width: 0;
}
.fallback-rule {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 0.5rem;
  width: 100%;
  border-top: 1px solid var(--p-surface-700);
  padding-top: 1rem;
}
.quality-list label {
  display: flex;
  align-items: center;
  gap: 0.5rem;
  cursor: pointer;
  min-height: 2.6rem;
  padding: 0.4rem 0.7rem;
  border-radius: 0.6rem;
  background: var(--p-surface-800);
  overflow-wrap: anywhere;
}
.quality-list label:has(:checked) {
  color: var(--color-primary);
  outline: 1px solid currentColor;
}
.quality-list input {
  accent-color: var(--color-primary);
}
</style>
<style>
#title-group-view {
  .p-tabpanel {
    line-height: 0 !important;
  }
  .p-tabpanels {
    padding: 0 !important;
  }
}
</style>

<style scoped>
.version-filter {
  color: inherit;
  font: inherit;
  background: var(--color-background-secondary);
  border-radius: 0.5rem;
  padding: 0.45rem;
  border: 1px solid color-mix(in srgb, currentColor 25%, transparent);
}
</style>
