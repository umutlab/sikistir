<script lang="ts">
  import Bell from '@lucide/svelte/icons/bell'
  import BellOff from '@lucide/svelte/icons/bell-off'
  import Languages from '@lucide/svelte/icons/languages'
  import SunMoon from '@lucide/svelte/icons/sun-moon'
  import type { Locale } from '../format'
  import { t } from '../i18n'

  type Props = {
    locale: Locale
    checksUpdates: boolean
    onlanguage: () => void
    ontheme: () => void
    onupdates: () => void
  }
  let { locale, checksUpdates, onlanguage, ontheme, onupdates }: Props = $props()
</script>

<header>
  <h1>Sıkıştır</h1>
  <button
    class="ghost"
    aria-label={t('button.updates', locale)}
    aria-pressed={checksUpdates}
    title={t(checksUpdates ? 'updates.on' : 'updates.off', locale)}
    onclick={onupdates}
  >
    {#if checksUpdates}<Bell size={18} aria-hidden="true" />{:else}<BellOff size={18} aria-hidden="true" />{/if}
  </button>
  <button class="ghost" aria-label={t('button.language', locale)} title={t('button.language', locale)} onclick={onlanguage}>
    <Languages size={18} aria-hidden="true" />
    <span>{locale.toUpperCase()}</span>
  </button>
  <button class="ghost" aria-label={t('button.theme', locale)} title={t('button.theme', locale)} onclick={ontheme}>
    <SunMoon size={18} aria-hidden="true" />
  </button>
</header>

<style>
  header {
    display: flex;
    align-items: center;
    gap: 4px;
    padding: 8px 16px;
    border-bottom: 1px solid var(--border);
  }
  h1 {
    margin: 0 auto 0 0;
    font-size: 1.125rem;
    color: var(--primary);
  }
</style>
