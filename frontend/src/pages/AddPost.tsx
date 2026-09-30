import { useLang } from '../i18n/LangContext'

export function AddPost() {
  const { t, pick } = useLang()

  return (
    <div className="h-full overflow-y-auto p-4">
      <div className="mx-auto max-w-xl space-y-4">
        <h1 className="text-2xl font-bold">{t.addPost}</h1>

        <fieldset className="fieldset rounded-box border border-base-300 bg-base-100 p-4">
          <label className="fieldset-legend">
            {pick({ en: 'Post URL', zh: '貼文連結' })}
          </label>
          <input
            type="url"
            className="input w-full"
            placeholder="https://www.threads.com/@hyz.physio/post/DbP26qdmgIx"
          />

          <label className="fieldset-legend">{pick({ en: 'Muscle or tendon', zh: '肌肉或肌腱' })}</label>
          <select className="select w-full" defaultValue="">
            <option value="" disabled>
              {pick({ en: 'Choose a part…', zh: '選擇部位…' })}
            </option>
            <option>{pick({ en: 'Auto-detect (coming later)', zh: '自動偵測（稍後推出）' })}</option>
          </select>

          <label className="fieldset-legend">{pick({ en: 'Tab', zh: '分類頁籤' })}</label>
          <div className="join join-vertical w-full">
            <button type="button" className="btn join-item justify-start">
              {t.tabs.myth}
            </button>
            <button type="button" className="btn join-item justify-start">
              {t.tabs.misinfo}
            </button>
            <button type="button" className="btn join-item justify-start">
              {t.tabs.effective}
            </button>
          </div>

          <label className="fieldset-legend">{pick({ en: 'Content type', zh: '內容類型' })}</label>
          <div className="flex flex-wrap gap-2">
            {(['training', 'stretch', 'pain_relief', 'healing'] as const).map((c) => (
              <span key={c} className="badge badge-outline">
                {t.categories[c]}
              </span>
            ))}
          </div>
        </fieldset>

        <div className="alert alert-warning text-sm">
          <p>
            {pick({
              en: 'Submitting needs a registered account — that part arrives in Phase 3.',
              zh: '送出需要註冊帳號——這部分會在第 3 階段完成。',
            })}
          </p>
        </div>

        <button type="button" className="btn btn-primary" disabled>
          {pick({ en: 'Submit for review', zh: '送出審核' })}
        </button>
      </div>
    </div>
  )
}
