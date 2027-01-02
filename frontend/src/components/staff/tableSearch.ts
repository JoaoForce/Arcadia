export function searchable(value: string) {
  return value.normalize('NFD').replace(/\p{M}/gu, '').trim().toLowerCase()
}
export const pageProps = {
  paginatorTemplate: 'FirstPageLink PrevPageLink CurrentPageReport NextPageLink LastPageLink',
  currentPageReportTemplate: '{first}–{last} / {totalRecords}',
  rows: 20,
}
