import { useCallback, useEffect, useMemo, useState } from 'react'
import { useLocation } from 'react-router-dom'
import { bySlug, humanize, resolveMesh, symmetryKey, type Muscle } from '../data/catalog'
import { InfoPanel } from '../components/InfoPanel'
import { useComments } from '../hooks/useComments'
import { usePosts, type PostTab } from '../hooks/usePosts'
import { useLang } from '../i18n/LangContext'
import { ViewerCanvas } from '../three/ViewerCanvas'

type Sel = { slug: string | null; mesh: string | null }
type Snap = 'peek' | 'half' | 'full'

const NEXT: Record<Snap, Snap> = { peek: 'half', half: 'full', full: 'peek' }

export function Viewer() {
  const { pick } = useLang()
  const location = useLocation()
  const [sel, setSel] = useState<Sel | null>(null)
  const [snap, setSnap] = useState<Snap>('peek')
  const [postTab, setPostTab] = useState<PostTab>('myth')

  useEffect(() => {
    const params = new URLSearchParams(location.search)
    const slug = params.get('slug')
    const mesh = params.get('mesh')
    if (slug) {
      setSel({ slug, mesh: null })
      setSnap((s) => (s === 'peek' ? 'half' : s))
      return
    }
    if (mesh) {
      setSel({ slug: null, mesh })
      setSnap((s) => (s === 'peek' ? 'half' : s))
    }
  }, [location.search])

  const muscle = sel?.slug ? (bySlug.get(sel.slug) ?? null) : null
  const partTarget =
    muscle?.slug ?? (sel?.mesh ? `mesh:${symmetryKey(sel.mesh).toLowerCase()}` : null)
  const commentTitle = muscle ? pick(muscle.name) : sel?.mesh ? humanize(sel.mesh) : null
  const comments = useComments(partTarget)
  const posts = usePosts(partTarget, postTab)

  const needles = useMemo(() => {
    if (!sel) return null
    if (sel.slug) {
      const m = bySlug.get(sel.slug)
      return m ? m.meshes.map((x) => x.toLowerCase()) : null
    }
    if (sel.mesh) return [symmetryKey(sel.mesh).toLowerCase()]
    return null
  }, [sel])

  const handleSelect = useCallback((meshName: string | null) => {
    if (!meshName) {
      setSel(null)
      return
    }
    setSel({ slug: resolveMesh(meshName), mesh: meshName })
    setSnap((s) => (s === 'peek' ? 'half' : s))
  }, [])

  const pickMuscle = useCallback((m: Muscle) => {
    setSel({ slug: m.slug, mesh: null })
    setSnap((s) => (s === 'peek' ? 'half' : s))
  }, [])

  const clear = useCallback(() => setSel(null), [])

  const panel = (showSearch: boolean) => (
    <InfoPanel
      muscle={muscle}
      meshName={sel?.mesh ?? null}
      onPickMuscle={pickMuscle}
      onClear={clear}
      showSearch={showSearch}
      showComments={showSearch}
      showPosts={showSearch}
      comments={{ target: partTarget, title: commentTitle, state: comments }}
      posts={{ tab: postTab, setTab: setPostTab, state: posts }}
    />
  )

  return (
    <div className="flex h-full min-h-0 flex-col lg:flex-row">
      {/* Left fixed menu — desktop */}
      <aside className="hidden w-96 shrink-0 flex-col overflow-y-auto border-r border-base-300 bg-base-100 lg:flex">
        {panel(true)}
      </aside>

      {/* Right main pane — the 3D body, with the mobile panel underneath it */}
      <div className="flex min-h-0 min-w-0 flex-1 flex-col">
        <div className="relative min-h-0 flex-1">
          <ViewerCanvas needles={needles} onSelect={handleSelect} />
        </div>

        {/* Mobile bottom sheet with three snap states */}
        <div
          className={`sheet sheet-${snap} flex shrink-0 flex-col overflow-hidden rounded-t-3xl border-t border-base-300 bg-base-100 lg:hidden`}
        >
          <button
            type="button"
            className="shrink-0 py-2"
            aria-label="resize panel"
            onClick={() => setSnap((s) => NEXT[s])}
          >
            <span className="mx-auto block h-1 w-10 rounded-full bg-base-300" />
          </button>
          <div className="min-h-0 flex-1 overflow-y-auto">{panel(snap !== 'peek')}</div>
        </div>
      </div>
    </div>
  )
}
