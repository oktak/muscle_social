import { useState } from 'react'
import type { PostCategory, PostState, PostTab } from '../hooks/usePosts'
import { useLang } from '../i18n/LangContext'
import { PostCard } from './PostCard'

type Props = {
  tab: PostTab
  setTab: (tab: PostTab) => void
  state: PostState
}

const TABS: PostTab[] = ['myth', 'misinfo', 'effective']
const CATEGORIES: PostCategory[] = ['training', 'stretch', 'pain_relief', 'healing']

export function SocialTabs({ tab, setTab, state }: Props) {
  const { t } = useLang()
  const [category, setCategory] = useState<PostCategory | 'all'>('all')
  const items = category === 'all' ? state.items : state.items.filter((p) => p.category === category)

  return (
    <div className="pt-1">
      <h3 className="mb-2 text-sm font-semibold">{t.socialLinks}</h3>
      <div role="tablist" className="tabs tabs-boxed tabs-sm bg-base-200">
        {TABS.map((k) => (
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

      <div className="mt-2 flex flex-wrap items-center gap-1">
        <span className="text-xs opacity-60">{t.filterCategory}</span>
        <button
          type="button"
          className={`btn btn-xs ${category === 'all' ? 'btn-primary' : 'btn-ghost'}`}
          onClick={() => setCategory('all')}
        >
          {t.allCategories}
        </button>
        {CATEGORIES.map((c) => (
          <button
            key={c}
            type="button"
            className={`btn btn-xs ${category === c ? 'btn-primary' : 'btn-ghost'}`}
            onClick={() => setCategory(c)}
          >
            {t.categories[c]}
          </button>
        ))}
      </div>

      <div className="mt-2 space-y-2">
        {state.loading ? (
          <span className="loading loading-spinner loading-sm" />
        ) : state.error ? (
          <div className="alert alert-error py-2 text-xs">{state.error}</div>
        ) : items.length === 0 ? (
          <p className="rounded-box border border-dashed border-base-300 p-3 text-sm opacity-60">
            {t.noPosts}
          </p>
        ) : (
          items.map((post) => <PostCard key={post.id} post={post} />)
        )}
      </div>
    </div>
  )
}
