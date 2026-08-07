<script setup lang="ts">
import { withBase } from 'vitepress'
</script>

<template>
  <section class="home-hero" aria-label="CyberSec OS">
    <div class="home-hero__atmosphere" aria-hidden="true"></div>
    <p class="home-hero__eyebrow">authorized operator toolkit</p>
    <h1 class="home-hero__brand">
      <span class="home-hero__brand-line">CyberSec</span>
      <span class="home-hero__brand-line home-hero__brand-line--accent">OS</span>
    </h1>
    <p class="home-hero__status">
      <span class="home-hero__status-text">daily-driver security toolkit</span><span class="home-hero__caret" aria-hidden="true"></span>
    </p>
    <p class="home-hero__lead">
      Install, update, launch, and orchestrate tools on Linux, macOS, and Windows. Not another Kali installer.
    </p>
    <div class="home-hero__actions">
      <a class="home-hero__btn home-hero__btn--primary" :href="withBase('/getting-started')">
        <span class="home-hero__btn-label">Get started</span>
      </a>
      <a class="home-hero__btn home-hero__btn--secondary" :href="withBase('/responsible-use')">
        <span class="home-hero__btn-label">Responsible use</span>
      </a>
      <a class="home-hero__text-link" :href="withBase('/cli')">CLI reference →</a>
    </div>
    <p class="home-hero__session" aria-hidden="true">
      linux · macos · windows · authorized
    </p>
  </section>
</template>
