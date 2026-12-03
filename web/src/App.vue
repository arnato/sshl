<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import type { Host, HostsPayload } from './types'

type SortKey = 'index' | 'alias' | 'hostname' | 'user' | 'port'
type Row = { h: Host; index: number }

const hosts = ref<Host[]>([])
const path = ref('')
const query = ref('')
const error = ref('')
const notice = ref('')
const sortKey = ref<SortKey>('index')
const sortAsc = ref(true)

const columns: { key: SortKey; label: string }[] = [
  { key: 'index', label: '#' },
  { key: 'alias', label: 'HOST' },
  { key: 'hostname', label: 'INDIRIZZO' },
  { key: 'user', label: 'UTENTE' },
  { key: 'port', label: 'PORTA' },
]

function portOf(h: Host) {
  return h.port ?? '22'
}

function shortPath(p: string) {
  return p
    .replace(/\\/g, '/')
    .replace(/^(?:[A-Za-z]:)?\/(?:Users|home)\/[^/]+/, '~')
}

function sortValue(r: Row): string | number {
  switch (sortKey.value) {
    case 'index': return r.index
    case 'port': return Number(portOf(r.h)) || 0
    case 'alias': return r.h.alias.toLowerCase()
    case 'hostname': return (r.h.hostname ?? '').toLowerCase()
    case 'user': return (r.h.user ?? '').toLowerCase()
  }
}

const rows = computed<Row[]>(() => {
  const q = query.value.trim().toLowerCase()
  let list: Row[] = hosts.value.map((h, i) => ({ h, index: i + 1 }))
  if (q) {
    list = list.filter(({ h }) =>
      [h.alias, h.hostname, h.user, portOf(h), ...h.identity]
        .filter(Boolean)
        .some((v) => String(v).toLowerCase().includes(q)),
    )
  }
  const dir = sortAsc.value ? 1 : -1
  return [...list].sort((a, b) => {
    const x = sortValue(a)
    const y = sortValue(b)
    return (x < y ? -1 : x > y ? 1 : 0) * dir
  })
})

function sortBy(k: SortKey) {
  if (sortKey.value === k) {
    sortAsc.value = !sortAsc.value
  } else {
    sortKey.value = k
    sortAsc.value = true
  }
}

async function load() {
  try {
    const r = await fetch('/api/hosts')
    if (!r.ok) throw new Error(`HTTP ${r.status}`)
    const data: HostsPayload = await r.json()
    hosts.value = data.hosts
    path.value = data.path
  } catch (e) {
    error.value = `Impossibile caricare gli host: ${e}`
  }
}

async function openTerminal(alias: string) {
  notice.value = ''
  error.value = ''
  try {
    const r = await fetch('/api/open', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ alias }),
    })
    if (!r.ok) {
      const j = await r.json().catch(() => ({}))
      throw new Error(j.error ?? `HTTP ${r.status}`)
    }
    notice.value = `Terminale aperto per ${alias}`
  } catch (e) {
    error.value = `Impossibile aprire il terminale: ${e}`
  }
}

onMounted(load)
</script>

<template>
  <main>
    <header>
      <h1>SSH hosts</h1>
      <span class="meta">{{ hosts.length }} host · {{ shortPath(path) }}</span>
      <input v-model="query" type="search" placeholder="Filtra host…" autofocus />
    </header>

    <p v-if="error" class="msg err">{{ error }}</p>
    <p v-else-if="notice" class="msg ok">{{ notice }}</p>

    <table>
      <thead>
        <tr>
          <th
            v-for="c in columns"
            :key="c.key"
            class="sortable"
            @click="sortBy(c.key)"
          >
            {{ c.label }}
            <span v-if="sortKey === c.key">{{ sortAsc ? '▲' : '▼' }}</span>
          </th>
          <th>CHIAVE</th>
          <th></th>
        </tr>
      </thead>
      <tbody>
        <tr v-for="r in rows" :key="r.index">
          <td class="num">{{ r.index }}</td>
          <td class="alias">{{ r.h.alias }}</td>
          <td>{{ r.h.hostname ?? '–' }}</td>
          <td>{{ r.h.user ?? '–' }}</td>
          <td>{{ portOf(r.h) }}</td>
          <td class="key">{{ r.h.identity.length ? r.h.identity.map(shortPath).join(', ') : '–' }}</td>
          <td><button @click="openTerminal(r.h.alias)">Apri terminale</button></td>
        </tr>
        <tr v-if="!rows.length">
          <td colspan="7" class="empty">Nessun host</td>
        </tr>
      </tbody>
    </table>
  </main>
</template>

<style scoped>
main { padding: 20px 24px; }
header { display: flex; align-items: baseline; gap: 14px; flex-wrap: wrap; margin-bottom: 14px; }
h1 { font-size: 18px; margin: 0; }
.meta { color: var(--muted); }
input {
  margin-left: auto;
  padding: 6px 10px;
  min-width: 220px;
  border: 1px solid var(--line);
  border-radius: 6px;
  background: var(--bg);
  color: var(--fg);
}
table { width: 100%; border-collapse: collapse; }
th, td { text-align: left; padding: 8px 10px; border-bottom: 1px solid var(--line); }
th { background: var(--head); color: var(--muted); font-size: 12px; letter-spacing: .04em; }
th.sortable { cursor: pointer; user-select: none; }
.num { color: var(--muted); }
.alias { font-weight: 600; color: var(--accent); }
.key { color: var(--muted); font-size: 12px; }
.empty { text-align: center; color: var(--muted); padding: 24px; }
button {
  padding: 4px 10px;
  border: 0;
  border-radius: 6px;
  background: var(--accent);
  color: var(--accent-fg);
  cursor: pointer;
  white-space: nowrap;
}
.msg { margin: 0 0 12px; padding: 8px 10px; border-radius: 6px; }
.err { background: rgba(220, 38, 38, .12); color: #dc2626; }
.ok { background: rgba(22, 163, 74, .12); color: #16a34a; }
</style>
