import raw from '@shared/muscles.json'

export type Bi = { en: string; zh: string }

export type Muscle = {
  slug: string
  kind: 'muscle' | 'tendon'
  region: string
  meshes: string[]
  name: Bi
  summary: Bi
  description: Bi
  training: Bi
  care: Bi
}

export const MUSCLES: Muscle[] = raw.muscles as Muscle[]

export const bySlug = new Map(MUSCLES.map((m) => [m.slug, m]))

/** three.js turns "left latissimus dorsi" into "left_latissimus_dorsi" — put the spaces back. */
export function normalizeMeshName(meshName: string): string {
  return meshName.replace(/_/g, ' ').replace(/\s+/g, ' ').trim()
}

/** "left latissimus dorsi" -> "latissimus dorsi" (so both sides count as one muscle) */
export function symmetryKey(meshName: string): string {
  return normalizeMeshName(meshName)
    .toLowerCase()
    .replace(/\b(left|right)\b\s*/g, ' ')
    .trim()
}

/** longest substring wins, so "long head of biceps brachii" beats "biceps brachii" */
const MESH_INDEX: { needle: string; slug: string }[] = MUSCLES.flatMap((m) =>
  m.meshes.map((needle) => ({ needle: needle.toLowerCase(), slug: m.slug })),
).sort((a, b) => b.needle.length - a.needle.length)

/** Turn a GLB mesh name into a curated slug, or null when we have not written about it. */
export function resolveMesh(meshName: string): string | null {
  const n = normalizeMeshName(meshName).toLowerCase()
  for (const { needle, slug } of MESH_INDEX) {
    if (n.includes(needle)) return slug
  }
  return null
}

export function parseTarget(target: string): { slug: string | null; mesh: string | null } {
  if (target.startsWith('mesh:')) return { slug: null, mesh: target.slice(5) }
  return { slug: target, mesh: null }
}

/** "abdominal part of left pectoralis major" -> "Abdominal part of left pectoralis major" */
function humanize(meshName: string): string {
  return normalizeMeshName(meshName)
    .split(' ')
    .map((w) => (w.length <= 2 ? w : w[0].toUpperCase() + w.slice(1)))
    .join(' ')
}

export function searchMuscles(query: string): Muscle[] {
  const q = query.trim().toLowerCase()
  if (!q) return MUSCLES
  return MUSCLES.filter(
    (m) =>
      m.name.en.toLowerCase().includes(q) ||
      m.name.zh.includes(query.trim()) ||
      m.slug.includes(q) ||
      m.region.includes(q),
  )
}

export { humanize }
