<script lang="ts">
  import type { ComponentProps } from 'svelte'
  import { t } from '../i18n'
  import type { Job } from '../jobs'
  import JobRow from './JobRow.svelte'

  let { jobs, ...rest }: { jobs: Job[] } & Omit<ComponentProps<typeof JobRow>, 'job'> = $props()
</script>

<ul aria-label={t('list.label', rest.locale)}>
  {#each jobs as job (job.path)}
    <JobRow {job} {...rest} />
  {/each}
</ul>

<style>
  ul {
    display: flex;
    flex-direction: column;
    gap: 6px;
    margin: 0;
    padding: 0;
    list-style: none;
    overflow-y: auto;
    min-height: 0;
    flex: 1;
  }
</style>
