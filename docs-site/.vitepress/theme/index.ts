import DefaultTheme from 'vitepress/theme'
import './custom.css'
import HomeHero from './components/HomeHero.vue'
import { nextTick, onMounted, watch } from 'vue'
import { useRoute } from 'vitepress'
import type { EnhanceAppContext } from 'vitepress'

function bindReveals() {
  const nodes = document.querySelectorAll('.reveal')
  if (!nodes.length) return
  if (window.matchMedia('(prefers-reduced-motion: reduce)').matches) {
    nodes.forEach((n) => n.classList.add('is-visible'))
    return
  }
  const io = new IntersectionObserver(
    (entries) => {
      for (const e of entries) {
        if (e.isIntersecting) {
          e.target.classList.add('is-visible')
          io.unobserve(e.target)
        }
      }
    },
    { threshold: 0.12, rootMargin: '0px 0px -8% 0px' },
  )
  nodes.forEach((n) => io.observe(n))
}

function syncPageAttr(path: string) {
  const normalized = path.replace(/\/$/, '') || '/'
  const isHome = normalized === '/' || normalized.endsWith('/cybersec-tools-installer')
  document.documentElement.dataset.page = isHome ? 'home' : 'docs'
}

export default {
  extends: DefaultTheme,
  setup() {
    const route = useRoute()
    onMounted(() => {
      syncPageAttr(route.path)
      bindReveals()
    })
    watch(
      () => route.path,
      (path) => {
        syncPageAttr(path)
        nextTick(() => bindReveals())
      },
    )
  },
  enhanceApp({ app }: EnhanceAppContext) {
    app.component('HomeHero', HomeHero)
  },
}
