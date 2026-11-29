import type { Usage } from '../auth/AuthContext'
import { useLang } from '../i18n/LangContext'
import { countWords } from '../words'

type Props = {
  usage: Usage | null
  draft: string
}

export function WordMeter({ usage, draft }: Props) {
  const { t } = useLang()
  if (!usage) return null

  const used = usage.used + countWords(draft)
  const remaining = Math.max(0, usage.limit - used)

  return (
    <div className="space-y-1">
      <div className="flex justify-between text-xs opacity-70">
        <span>{t.remainingToday}</span>
        <span className={remaining === 0 ? 'text-error' : ''}>{t.wordsLeft(remaining)}</span>
      </div>
      <progress
        className="progress progress-primary w-full"
        value={Math.min(used, usage.limit)}
        max={usage.limit}
      />
      {used > usage.limit && <p className="text-xs text-error">{t.commentOverLimit}</p>}
    </div>
  )
}
