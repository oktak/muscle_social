import { useMemo, useState } from 'react'
import { searchMuscles, type Muscle } from '../data/catalog'
import { useLang } from '../i18n/LangContext'

type Props = {
  onPick: (m: Muscle) => void
  compact?: boolean
}

export function SearchBox({ onPick, compact }: Props) {
  const { t, lang, pick } = useLang()
  const [q, setQ] = useState('')
  const results = useMemo(() => searchMuscles(q), [q])

  return (
    <div className={compact ? '' : 'p-4'}>
      <label className="input input-sm w-full">
        <svg viewBox="0 0 24 24" className="h-4 w-4 opacity-60" fill="none" stroke="currentColor" strokeWidth="2">
          <circle cx="11" cy="11" r="7" />
          <path d="m20 20-3.5-3.5" strokeLinecap="round" />
        </svg>
        <input
          type="search"
          value={q}
          onChange={(e) => setQ(e.target.value)}
          placeholder={t.searchPlaceholder}
          aria-label={t.searchPlaceholder}
        />
      </label>
      <ul className="menu mt-2 max-h-72 w-full overflow-y-auto p-0">
        {results.map((m) => (
          <li key={m.slug}>
            <button
              type="button"
              onClick={() => {
                onPick(m)
                setQ('')
              }}
            >
              <span className="truncate">{lang === 'en' ? m.name.en : m.name.zh}</span>
              <span className="badge badge-ghost badge-xs shrink-0">
                {m.kind === 'tendon' ? t.kind.tendon : t.kind.muscle}
              </span>
            </button>
          </li>
        ))}
        {results.length === 0 && (
          <li className="px-3 py-2 text-sm opacity-60">{t.searchEmpty}</li>
        )}
      </ul>
      {q === '' && <p className="mt-1 text-xs opacity-50">{pick({ en: `${results.length} parts`, zh: `共 ${results.length} 個部位` })}</p>}
    </div>
  )
}
