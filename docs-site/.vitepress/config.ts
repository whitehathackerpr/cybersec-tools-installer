import { defineConfig } from 'vitepress'

const siteBase = '/cybersec-tools-installer/'

export default defineConfig({
  title: 'CyberSec OS',
  description: 'Authorized operator toolkit — install, launch, and orchestrate security tools on your host OS',
  base: siteBase,
  cleanUrls: true,
  ignoreDeadLinks: true,
  appearance: true,
  head: [
    ['link', { rel: 'preconnect', href: 'https://fonts.googleapis.com' }],
    ['link', { rel: 'preconnect', href: 'https://fonts.gstatic.com', crossorigin: '' }],
    [
      'link',
      {
        rel: 'stylesheet',
        href: 'https://fonts.googleapis.com/css2?family=IBM+Plex+Mono:wght@400;500;600&family=Outfit:wght@400;500;600;700&display=swap',
      },
    ],
    ['meta', { name: 'theme-color', content: '#f4faf6', media: '(prefers-color-scheme: light)' }],
    ['meta', { name: 'theme-color', content: '#0b1210', media: '(prefers-color-scheme: dark)' }],
  ],
  themeConfig: {
    logo: undefined,
    siteTitle: 'CyberSec OS',
    nav: [
      { text: 'Docs', link: '/getting-started' },
      {
        text: 'Operate',
        items: [
          { text: 'Getting Started', link: '/getting-started' },
          { text: 'Doctor', link: '/doctor' },
          { text: 'CLI', link: '/cli' },
          { text: 'Profiles', link: '/profiles' },
          { text: 'Tool Catalog', link: '/tool-catalog' },
          { text: 'Workflows', link: '/workflows' },
          { text: 'Desktop', link: '/desktop' },
          { text: 'Docker', link: '/docker' },
          { text: 'FAQ', link: '/faq' },
        ],
      },
      {
        text: 'Build',
        items: [
          { text: 'Architecture', link: '/architecture' },
          { text: 'Plugin Guide', link: '/plugin-guide' },
          { text: 'Custom Tools', link: '/custom-tools' },
          { text: 'Signing', link: '/signing' },
          { text: 'Comparison', link: '/comparison' },
        ],
      },
      {
        text: 'Policy',
        items: [
          { text: 'Responsible Use', link: '/responsible-use' },
          { text: 'Security', link: '/security' },
          { text: 'Support', link: '/support' },
        ],
      },
      { text: 'Wiki', link: 'https://github.com/whitehathackerpr/cybersec-tools-installer/wiki' },
    ],
    sidebar: [
      {
        text: 'Operate',
        items: [
          { text: 'Getting Started', link: '/getting-started' },
          { text: 'Doctor', link: '/doctor' },
          { text: 'CLI Reference', link: '/cli' },
          { text: 'Profiles', link: '/profiles' },
          { text: 'Tool Catalog', link: '/tool-catalog' },
          { text: 'Workflows', link: '/workflows' },
          { text: 'Desktop', link: '/desktop' },
          { text: 'Docker', link: '/docker' },
          { text: 'Backup', link: '/backup' },
          { text: 'FAQ', link: '/faq' },
        ],
      },
      {
        text: 'Build',
        items: [
          { text: 'Architecture', link: '/architecture' },
          { text: 'Plugin Guide', link: '/plugin-guide' },
          { text: 'Custom Tools', link: '/custom-tools' },
          { text: 'Signing', link: '/signing' },
          { text: 'SDKs', link: '/sdks' },
          { text: 'Migration', link: '/migration' },
          { text: 'Comparison', link: '/comparison' },
          { text: 'Contributing', link: '/contributing' },
        ],
      },
      {
        text: 'Policy',
        items: [
          { text: 'Responsible Use', link: '/responsible-use' },
          { text: 'Security', link: '/security' },
          { text: 'Support', link: '/support' },
        ],
      },
    ],
    socialLinks: [
      { icon: 'github', link: 'https://github.com/whitehathackerpr/cybersec-tools-installer' },
    ],
    footer: {
      message: 'Docs site = polished UI · Wiki = GitHub-native · platform/docs = specs',
      copyright: 'MIT · Authorized use only',
    },
    search: { provider: 'local' },
  },
})
