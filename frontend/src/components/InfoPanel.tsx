import { useState } from 'react'
import type { Muscle } from '../data/catalog'
import { humanize } from '../data/catalog'
import type { CommentState } from '../hooks/useComments'
import { useLang } from '../i18n/LangContext'
import { CommentList } from './CommentList'
import { SearchBox } from './SearchBox'

type Tab = 'myth' | 'misinfo' | 'effective'

type Props = {
  muscle: Muscle | null
  meshName: string | null
  onPickMuscle: (m: Muscle) => void
  onClear: () => void
  /** mobile peek state keeps the panel short: the search list is hidden once something is picked */
  showSearch?: boolean
  showComments?: boolean
  comments: {
    target: string | null
    title: string | null
    state: CommentState
  }
}

function LangToggle() {
  const { lang, setLang, t } = useLang()
  return (
    <div className="join shrink-0" aria-label={t.language}>
      <button
        type="button"
        className={`btn join-item btn-xs ${lang === 'en' ? 'btn-primary' : ''}`}
        onClick={() => setLang('en')}
      >
        EN
      </button>
      <button
        type="button"
        className={`btn join-item btn-xs ${lang === 'zh' ? 'btn-primary' : ''}`}
        onClick={() => setLang('zh')}
      >
        繁
      </button>
    </div>
  )
}

function Section({ title, children }: { title: string; children: React.ReactNode }) {
  return (
    <details className="collapse-arrow collapse border border-base-300 bg-base-100">
      <summary className="collapse-title min-h-0 py-2 text-sm font-semibold">{title}</summary>
      <div className="collapse-content text-sm leading-relaxed">
        <p>{children}</p>
      </div>
    </details>
  )
}

export function InfoPanel({
  muscle,
  meshName,
  onPickMuscle,
  onClear,
  showSearch = true,
  showComments = true,
  comments,
}: Props) {
  const { t, pick } = useLang()
  const [tab, setTab] = useState<Tab>('myth')

  const regionLabel = (r: string) => (t.regions as Record<string, string>)[r] ?? r
  const withSearch = showSearch || (!muscle && !meshName)
  const somethingPicked = Boolean(muscle || meshName)

  return (
    <div className="flex min-h-0 flex-col">
      {/* When a part is picked the reading panel leads; otherwise the search list does. */}
      {withSearch && (
        <div className={somethingPicked ? 'order-2 border-t border-base-300' : 'order-1'}>
          <SearchBox onPick={onPickMuscle} />
        </div>
      )}

      <div className={`${somethingPicked ? 'order-1' : 'order-2'} p-4`}>
        {!muscle && !meshName && <p className="text-sm opacity-60">{t.pickSomething}</p>}

        {!muscle && meshName && (
          <div className="space-y-2">
            <div className="flex items-start justify-between gap-2">
              <h2 className="text-lg font-bold break-words">{humanize(meshName)}</h2>
              <LangToggle />
            </div>
            <p className="text-sm opacity-60">{t.notWritten}</p>
            <button type="button" className="btn btn-ghost btn-xs" onClick={onClear}>
              {t.close}
            </button>
          </div>
        )}

        {muscle && (
          <div className="space-y-3">
            <div className="flex items-start justify-between gap-2">
              <div className="min-w-0">
                <h2 className="truncate text-lg font-bold">{pick(muscle.name)}</h2>
                <div className="mt-1 flex flex-wrap gap-1">
                  <span className="badge badge-ghost badge-sm">
                    {muscle.kind === 'tendon' ? t.kind.tendon : t.kind.muscle}
                  </span>
                  <span className="badge badge-ghost badge-sm">{regionLabel(muscle.region)}</span>
                </div>
              </div>
              <LangToggle />
            </div>

            <p className="text-sm leading-relaxed">{pick(muscle.summary)}</p>

            <div className="flex flex-col gap-2">
              <Section title={t.description}>{pick(muscle.description)}</Section>
              <Section title={t.training}>{pick(muscle.training)}</Section>
              <Section title={t.care}>{pick(muscle.care)}</Section>
            </div>

            {/* Social posts, grouped by tab — filled in when the API is up (Phase 5). */}
            <div className="pt-1">
              <h3 className="mb-2 text-sm font-semibold">{t.socialLinks}</h3>
              <div role="tablist" className="tabs tabs-boxed tabs-sm bg-base-200">
                {(['myth', 'misinfo', 'effective'] as const).map((k) => (
                  <button
                    key={k}
                    type="button"
                    role="tab"
                    aria-selected={tab === k}
                    className={`tab ${tab === k ? 'tab-active' : ''}`}
                    onClick={() => setTab(k)}
                  >
                    {t.tabs[k]}
                  </button>
                ))}
              </div>
              <div className="mt-2 rounded-box border border-dashed border-base-300 p-3 text-sm opacity-60">
                {t.noPosts}
              </div>
            </div>

          </div>
        )}

        {showComments && comments.target && comments.title && (
          <div className="pt-1 pb-4">
            <CommentList title={comments.title} state={comments.state} />
          </div>
        )}
      </div>
    </div>
  )
}
