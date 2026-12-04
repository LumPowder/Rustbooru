<script setup>
import { ref } from "vue";

const categories = ["Cosplays", "Art", "Other"];
const menuItems = ["Account", "Favorites", "Revisions"];
const isUserMenuOpen = ref(false);
const selectedMenuItem = ref("");

function toggleUserMenu() {
  isUserMenuOpen.value = !isUserMenuOpen.value;
}
</script>

<template>
  <main class="app-shell">
    <button
      class="account-toggle"
      type="button"
      aria-label="Toggle account menu"
      aria-controls="account-menu"
      :aria-expanded="isUserMenuOpen"
      @click="toggleUserMenu"
    >
      <img src="/viviicon.svg" alt="" />
    </button>

    <Transition name="drawer">
      <aside
        v-if="isUserMenuOpen"
        id="account-menu"
        class="user-drawer"
        aria-label="Account menu"
      >
        <div class="drawer-header">
          <img src="/viviicon.svg" alt="Vivi icon" />
        </div>
        <nav class="drawer-menu" aria-label="Account options">
          <button
            v-for="item in menuItems"
            :key="item"
            class="menu-button"
            :class="{ 'is-selected': selectedMenuItem === item }"
            type="button"
            :aria-pressed="selectedMenuItem === item"
            @click="selectedMenuItem = item"
          >
            {{ item }}
          </button>
        </nav>
      </aside>
    </Transition>

    <section class="main-content" aria-label="Rustbooru">
      <img
        class="brand-logo"
        src="/rustbooru_placeholder.svg"
        alt="Rustbooru"
      />

      <nav class="categories" aria-label="Browse categories">
        <button
          v-for="category in categories"
          :key="category"
          class="category-button"
          type="button"
        >
          {{ category }}
        </button>
      </nav>

      <form class="search-form" role="search" @submit.prevent>
        <label class="visually-hidden" for="booru-search">Search</label>
        <input id="booru-search" type="search" placeholder="Search..." />
        <button class="search-button" type="submit">Search</button>
      </form>

      <div class="marquee-container">
        <div class="marquee-track">
          <!-- Original items -->
          <div class="marquee-item">
            <img
              class="brand-logo"
              src="/rustbooru_placeholder.svg"
              alt="Rustbooru"
            />
          </div>
          <div class="marquee-item">
            <img
              class="brand-logo"
              src="/rustbooru_placeholder.svg"
              alt="Rustbooru"
            />
          </div>
          <div class="marquee-item">
            <img
              class="brand-logo"
              src="/rustbooru_placeholder.svg"
              alt="Rustbooru"
            />
          </div>
          <div class="marquee-item">
            <img
              class="brand-logo"
              src="/rustbooru_placeholder.svg"
              alt="Rustbooru"
            />
          </div>

          <!-- Exact duplicate of items for a seamless loop -->
          <div class="marquee-item" aria-hidden="true">
            <img
              class="brand-logo"
              src="/rustbooru_placeholder.svg"
              alt="Rustbooru"
            />
          </div>
          <div class="marquee-item" aria-hidden="true">
            <img
              class="brand-logo"
              src="/rustbooru_placeholder.svg"
              alt="Rustbooru"
            />
          </div>
          <div class="marquee-item" aria-hidden="true">
            <img
              class="brand-logo"
              src="/rustbooru_placeholder.svg"
              alt="Rustbooru"
            />
          </div>
          <div class="marquee-item" aria-hidden="true">
            <img
              class="brand-logo"
              src="/rustbooru_placeholder.svg"
              alt="Rustbooru"
            />
          </div>
        </div>
      </div>
    </section>
  </main>
</template>

<style>
:root {
  font-family: Inter, Avenir, Helvetica, Arial, sans-serif;
  color: #f7eff8;
  background: #0f0710;
  font-synthesis: none;
  text-rendering: optimizeLegibility;
  -webkit-font-smoothing: antialiased;
  -moz-osx-font-smoothing: grayscale;
}

* {
  box-sizing: border-box;
}

body {
  min-width: 320px;
  min-height: 100vh;
  margin: 0;
}

button,
input {
  font: inherit;
}

button {
  color: inherit;
}

.app-shell {
  position: relative;
  min-height: 100vh;
  background:
    radial-gradient(ellipse at 50% 30%, rgba(87, 43, 82, 0.2), transparent 55%),
    #0f0710;
}

.main-content {
  display: flex;
  width: min(100%, 1200px);
  min-height: 100vh;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: clamp(1.25rem, 3vh, 2.25rem);
  margin-inline: auto;
  padding: clamp(5.5rem, 12vh, 8rem) clamp(1rem, 4vw, 3rem)
    clamp(2rem, 5vh, 4rem);
}

.brand-logo {
  display: block;
  width: clamp(10rem, 32vw, 22rem);
  max-width: 80vw;
  height: auto;
}

.categories {
  display: flex;
  flex-wrap: wrap;
  justify-content: center;
  gap: clamp(0.5rem, 2vw, 1.5rem);
}

.category-button {
  border: 0;
  border-radius: 0.6rem;
  padding: 0.45em 0.75em;
  background: transparent;
  color: #d7c7d8;
  cursor: pointer;
  font-size: clamp(1rem, 2.4vw, 1.4rem);
  transition: color 160ms ease, background-color 160ms ease;
}

.category-button:hover,
.category-button:focus-visible {
  background: rgba(235, 190, 235, 0.12);
  color: #fff;
}

.search-form {
  display: flex;
  width: min(100%, 42rem);
  min-height: clamp(2.8rem, 6vw, 3.5rem);
  overflow: hidden;
  border: 1px solid #513c52;
  border-radius: 0.85rem;
  background: #1b111d;
  transition: border-color 160ms ease, box-shadow 160ms ease;
}

.search-form:focus-within {
  border-color: #b985bd;
  box-shadow: 0 0 0 3px rgba(185, 133, 189, 0.16);
}

.search-form input {
  width: 100%;
  min-width: 0;
  border: 0;
  outline: 0;
  padding: 0.75rem 1rem;
  background: transparent;
  color: #fff;
  font-size: clamp(0.95rem, 2vw, 1.1rem);
}

.search-form input::placeholder {
  color: #a895aa;
}

.search-button {
  flex: 0 0 auto;
  border: 0;
  padding-inline: clamp(0.9rem, 3vw, 1.5rem);
  background: #563858;
  cursor: pointer;
  font-size: clamp(0.9rem, 2vw, 1rem);
  transition: background-color 160ms ease;
}

.search-button:hover,
.search-button:focus-visible {
  background: #704b73;
}

.image-row {
  display: flex;
  width: 100%;
  gap: clamp(0.65rem, 2vw, 1.25rem);
  overflow-x: auto;
  padding: 0.25rem 0 0.75rem;
  scrollbar-color: #644c65 #211724;
  scrollbar-width: thin;
}

.image-row img {
  display: block;
  width: clamp(8rem, 18vw, 13rem);
  aspect-ratio: 1;
  flex: 0 0 auto;
  border: 1px solid #49384b;
  border-radius: 0.75rem;
  background: #1b111d;
  object-fit: cover;
}

.account-toggle {
  position: fixed;
  z-index: 3;
  top: clamp(0.75rem, 2vw, 1.25rem);
  right: clamp(0.75rem, 2vw, 1.25rem);
  display: grid;
  width: clamp(2.75rem, 5vw, 3.5rem);
  aspect-ratio: 1;
  place-items: center;
  border: 1px solid #634a62;
  border-radius: 50%;
  padding: 0.2rem;
  background: #211724;
  cursor: pointer;
  transition: background-color 160ms ease, transform 160ms ease;
}

.account-toggle:hover,
.account-toggle:focus-visible {
  background: #39283c;
  transform: scale(1.05);
}

.account-toggle img {
  display: block;
  width: 100%;
  height: 100%;
  border-radius: 50%;
  object-fit: contain;
}

.user-drawer {
  position: fixed;
  z-index: 2;
  top: clamp(4.5rem, 8vw, 5.5rem);
  right: clamp(0.75rem, 2vw, 1.25rem);
  width: clamp(15rem, 28vw, 20rem);
  max-width: calc(100vw - 2rem);
  max-height: calc(100vh - 6rem);
  overflow-y: auto;
  border: 1px solid #49384b;
  border-radius: 1.25rem;
  padding: clamp(1rem, 3vw, 1.5rem);
  background: rgba(31, 20, 34, 0.98);
  box-shadow: 0 1rem 3rem rgba(0, 0, 0, 0.45);
  transform-origin: top right;
}

.drawer-header {
  display: grid;
  min-height: clamp(5rem, 12vw, 7rem);
  place-items: center;
  margin-bottom: 1rem;
}

.drawer-header img {
  width: clamp(4rem, 10vw, 5.5rem);
  aspect-ratio: 1;
  object-fit: contain;
}

.drawer-menu {
  display: grid;
  gap: 0.6rem;
}

.menu-button {
  width: 100%;
  border: 1px solid transparent;
  border-radius: 0.7rem;
  padding: 0.8rem 1rem;
  background: #291d2c;
  cursor: pointer;
  text-align: left;
  transition:
    background-color 160ms ease,
    border-color 160ms ease,
    transform 160ms ease;
}

.menu-button:hover,
.menu-button:focus-visible {
  border-color: #604963;
  background: #39283c;
}

.menu-button:active {
  transform: scale(0.98);
}

.menu-button.is-selected {
  border-color: #a47aa7;
  background: #4a3450;
}

.drawer-enter-active,
.drawer-leave-active {
  transition: opacity 180ms ease, transform 180ms ease;
}

.drawer-enter-from,
.drawer-leave-to {
  opacity: 0;
  transform: translateY(-0.5rem) scale(0.96);
}

.visually-hidden {
  position: absolute;
  width: 1px;
  height: 1px;
  overflow: hidden;
  clip: rect(0, 0, 0, 0);
  white-space: nowrap;
  clip-path: inset(50%);
}

@media (prefers-reduced-motion: reduce) {
  *,
  *::before,
  *::after {
    scroll-behavior: auto !important;
    transition-duration: 0.01ms !important;
    animation-duration: 0.01ms !important;
    animation-iteration-count: 1 !important;
  }
}

.marquee-container {
  overflow: hidden;
  width: 100%;
  /* Optional: Adds a smooth fade effect on the left and right edges */
  mask-image: linear-gradient(
    to right,
    transparent,
    black 10%,
    black 90%,
    transparent
  );
}

.marquee-track {
  display: flex;
  width: max-content; /* Ensures the track fits all items on one line */
  animation: scroll-left-to-right 45s linear infinite;
}

/* Optional: Pause scrolling when the user hovers over it */
.marquee-container:hover .marquee-track {
  animation-play-state: paused;
}

.marquee-item {
  flex-shrink: 0;
  padding: 0 2rem; /* Use padding instead of flex 'gap' so the 50% math stays exact */
}

@keyframes scroll-left-to-right {
  0% {
    transform: translateX(-50%);
  }
  100% {
    transform: translateX(0%);
  }
}

/* Accessibility: Respect user motion preferences */
@media (prefers-reduced-motion: reduce) {
  .marquee-track {
    animation: none;
  }
}

</style>
