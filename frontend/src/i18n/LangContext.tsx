import { createContext, useCallback, useContext, useEffect, useMemo, useState } from 'react'
import type { ReactNode } from 'react'
import { en } from './en'
import type { Dict } from './en'
import { zhTW } from './zh-TW'

export type Lang = 'en' | 'zh'
export type Bi = { en: string; zh: string }

const DICTS: Record<Lang, Dict> = { en, zh: zhTW }
const STORAGE_KEY = 'mt.lang'

type LangCtx = {
  lang: Lang
  t: Dict
  setLang: (l: Lang) => void
  toggle: () => void
  pick: (v: Bi | undefined | null) => string
}

const Ctx = createContext<LangCtx | null>(null)

function initialLang(): Lang {
  const saved = localStorage.getItem(STORAGE_KEY)
  if (saved === 'en' || saved === 'zh') return saved
  return navigator.language.toLowerCase().startsWith('zh') ? 'zh' : 'en'
}

export function LangProvider({ children }: { children: ReactNode }) {
  const [lang, setLangState] = useState<Lang>(initialLang)

  useEffect(() => {
    localStorage.setItem(STORAGE_KEY, lang)
    document.documentElement.lang = lang === 'zh' ? 'zh-Hant' : 'en'
  }, [lang])

  const setLang = useCallback((l: Lang) => setLangState(l), [])
  const toggle = useCallback(() => setLangState((p) => (p === 'en' ? 'zh' : 'en')), [])
  const pick = useCallback((v: Bi | undefined | null) => (v ? v[lang] : ''), [lang])

  const value = useMemo<LangCtx>(
    () => ({ lang, t: DICTS[lang], setLang, toggle, pick }),
    [lang, setLang, toggle, pick],
  )

  return <Ctx.Provider value={value}>{children}</Ctx.Provider>
}

export function useLang(): LangCtx {
  const v = useContext(Ctx)
  if (!v) throw new Error('useLang must be used inside LangProvider')
  return v
}
