import { humanize, MUSCLES, normalizeMeshName, resolveMesh, symmetryKey, type Bi } from './catalog'

export type PartOption = {
  value: string
  label: Bi
}

function curatedOptions(): PartOption[] {
  return MUSCLES.map((m) => ({ value: m.slug, label: m.name }))
}

export async function loadPartOptions(): Promise<PartOption[]> {
  const curated = curatedOptions()
  try {
    const res = await fetch('/mesh_mapping.json')
    if (!res.ok) return curated
    const rows = (await res.json()) as { name: string }[]
    const seen = new Set<string>(curated.map((o) => o.value))

    const meshes = rows
      .map((row) => normalizeMeshName(row.name))
      .filter((name) => !resolveMesh(name))
      .map((name) => {
        const key = symmetryKey(name)
        return {
          value: `mesh:${key.toLowerCase()}`,
          label: { en: humanize(key), zh: humanize(key) },
        }
      })
      .filter((option) => {
        if (seen.has(option.value)) return false
        seen.add(option.value)
        return true
      })
      .sort((a, b) => a.label.en.localeCompare(b.label.en))

    return [...curated, ...meshes]
  } catch {
    return curated
  }
}
