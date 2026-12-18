import type { Muscle } from '../data/catalog'
import { humanize } from '../data/catalog'
import type { CommentState } from '../hooks/useComments'
import type { PostState, PostTab } from '../hooks/usePosts'
import { useLang } from '../i18n/LangContext'
import { CommentList } from './CommentList'
import { SearchBox } from './SearchBox'
import { SocialTabs } from './SocialTabs'

type Props = {
  muscle: Muscle | null
  meshName: string | null
  onPickMuscle: (m: Muscle) => void
  onClear: () => void
  /** mobile peek state keeps the panel short: the search list is hidden once something is picked */
  showSearch?: boolean
  showComments?: boolean
  showPosts?: boolean
  comments: {
    target: string | null
    title: string | null
    state: CommentState
  }
  posts: {
    tab: PostTab
    setTab: (tab: PostTab) => void
    state: PostState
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
  showPosts = true,
  comments,
  posts,
}: Props) {
  const { t, pick } = useLang()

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
        {!muscle && !meshName && (
          <div className="space-y-3">
            <p className="text-sm opacity-60">{t.pickSomething}</p>
            <div className="rounded-box border border-dashed border-base-300 p-3 text-xs opacity-60">
              {t.disclaimer}
            </div>
          </div>
        )}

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

          </div>
        )}

        {showPosts && comments.target && (
          <div className="pt-1">
            <SocialTabs tab={posts.tab} setTab={posts.setTab} state={posts.state} />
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
