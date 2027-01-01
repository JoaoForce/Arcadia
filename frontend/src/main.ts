import { charcoal, primary } from './palette'
import { createApp, toRaw } from 'vue'
import App from './App.vue'
import { referrerPolicy } from './services/helpers'
import PrimeVue from 'primevue/config'
import 'primeicons/primeicons.css'
import 'virtual:custom-icons.css'
import 'primeflex/primeflex.css'
import Aura from '@primeuix/themes/aura'
import { createPinia } from 'pinia'
import router from './router'
import './assets/main.css'
import Tooltip from 'primevue/tooltip'
import { scrollShadows } from './directives/scrollShadows'
import DataTable from 'primevue/datatable'
import ToastService from 'primevue/toastservice'
import ConfirmationService from 'primevue/confirmationservice'
import type { ToastMessageOptions } from 'primevue/toast'
import { definePreset } from '@primeuix/themes'
import { createI18n } from 'vue-i18n'
import en from './i18n/en.json'
import fr from './i18n/fr.json'
import ptBR from './i18n/pt-BR.json'

const app = createApp(App)
// called by the referrerpolicy bindings the templates get at build time (vite-plugins/referrer-policy.ts)
app.config.globalProperties.$referrerPolicy = referrerPolicy

const CustomThemePreset = definePreset(Aura, {
  semantic: {
    primary,
    colorScheme: {
      light: {
        primary: { color: '{primary.700}', hoverColor: '{primary.800}', activeColor: '{primary.900}', contrastColor: '{surface.0}' },
        text: { mutedColor: '{surface.600}' },
      },
      dark: {
        surface: charcoal,
        content: { background: '{surface.900}', borderColor: '{surface.600}', hoverBackground: '{surface.700}' },
        formField: { background: '{surface.800}', borderColor: '{surface.500}', hoverBorderColor: '{surface.400}', placeholderColor: '{surface.400}' },
        text: { color: '{surface.50}', mutedColor: '{surface.400}', hoverMutedColor: '{surface.300}' },
      },
    },
  },
  components: {
    button: {
      colorScheme: {
        dark: {
          root: {
            // Aura's secondary buttons are 800 like the page background, shifted one step lighter to stand out from it
            secondary: {
              background: '{surface.700}',
              hoverBackground: '{surface.600}',
              activeBackground: '{surface.600}',
              borderColor: '{surface.700}',
              hoverBorderColor: '{surface.600}',
              activeBorderColor: '{surface.500}',
            },
          },
        },
      },
    },
  },
})
const savedLocale = localStorage.getItem('arcadia_locale')
const i18n = createI18n({
  locale: savedLocale === 'en' ? 'en' : 'pt-BR',
  fallbackLocale: 'en', // Fallback if a translation is missing
  messages: {
    en,
    fr,
    'pt-BR': ptBR,
  },
})

app.use(createPinia())
app.use(PrimeVue, {
  ...(savedLocale === 'en'
    ? {}
    : {
        locale: {
          emptyMessage: 'Nenhum registro encontrado',
          emptySearchMessage: 'Nenhum resultado encontrado',
          emptySelectionMessage: 'Nenhum item selecionado',
          searchMessage: '{0} resultados encontrados',
          selectionMessage: '{0} itens selecionados',
          aria: { firstPageLabel: 'Primeira página', prevPageLabel: 'Página anterior', nextPageLabel: 'Próxima página', lastPageLabel: 'Última página' },
        },
      }),
  theme: {
    preset: CustomThemePreset,
    options: {
      darkModeSelector: '.dark-theme',
    },
  },
})
app.use(router)
app.use(i18n)
app.use(ToastService)
app.use(ConfirmationService)
app.directive('tooltip', Tooltip)
app.directive('scroll-shadows', scrollShadows)

// clicking a column that isn't the sorted one sorts it descending first, on every table.
// DataTable only takes this as a per-table prop, so the default of its base component's prop is changed instead
Reflect.get(DataTable, 'extends').props.defaultSortOrder.default = -1

// PrimeVue can only pause its life timer on hover, not restart it, so timed
// toasts close through our own timer instead (`duration`, not `life`). The
// Toast in App.vue restarts it on hover and draws the progress bar.
type TimedToast = ToastMessageOptions & { duration?: number }
const toastTimers = new Map<TimedToast, ReturnType<typeof setTimeout>>()

// Also the <Toast> mouseleave handler, hence the event shape.
export function startToastTimer({ message }: { message: TimedToast }): void {
  message = toRaw(message)
  stopToastTimer({ message })
  if (!message.duration) return
  toastTimers.set(
    message,
    setTimeout(() => {
      toastTimers.delete(message)
      app.config.globalProperties.$toast.remove(message)
    }, message.duration),
  )
}

export function stopToastTimer({ message }: { message: TimedToast }): void {
  clearTimeout(toastTimers.get(toRaw(message)))
}

export function showToast(title: string, detail: string, severity: string, life?: number, closable: boolean = true, group: string = 'tr'): void {
  const message: TimedToast = { severity, summary: title, detail, duration: life, closable, group }
  app.config.globalProperties.$toast.add(message)
  startToastTimer({ message })
}

export function removeToastGroup(group: string): void {
  app.config.globalProperties.$toast.removeGroup(group)
}

export { i18n }

app.mount('#app')
