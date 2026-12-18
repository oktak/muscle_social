import { useLang } from '../i18n/LangContext'

export function Attributions() {
  const { t, pick } = useLang()

  const rows: { what: string; who: string; url: string; licence: string }[] = [
    {
      what: pick({ en: 'Anatomy meshes (BodyParts3D)', zh: '解剖模型（BodyParts3D）' }),
      who: '© The Database Center for Life Science',
      url: 'https://dbarchive.biosciencedbc.jp/en/bodyparts3d/download.html',
      licence: 'CC BY-SA 2.1 JP',
    },
    {
      what: pick({ en: 'Anatomy meshes (Z-Anatomy)', zh: '解剖模型（Z-Anatomy）' }),
      who: 'Gauthier Kervyn',
      url: 'https://github.com/Z-Anatomy/Models-of-human-anatomy',
      licence: 'CC BY-SA 4.0',
    },
    {
      what: pick({ en: '3D model, picking code, Chinese names', zh: '3D 模型、點選程式與中文名稱' }),
      who: '25qi/muscle-3d-site',
      url: 'https://github.com/25qi/muscle-3d-site',
      licence: 'MIT (code) / CC BY-SA (assets)',
    },
    {
      what: pick({ en: 'Mesh metadata, viewer patterns', zh: '模型資料與閱讀介面參考' }),
      who: 'JohanBellander/BodyExplorer',
      url: 'https://github.com/JohanBellander/BodyExplorer',
      licence: 'MIT (code) / CC BY-SA (assets)',
    },
    {
      what: pick({ en: 'UI reference', zh: '介面參考' }),
      who: 'Vector · 3D Muscle Explorer',
      url: 'https://vector-3d-muscle.pages.dev/',
      licence: 'MIT',
    },
    {
      what: pick({ en: 'CSS component library', zh: 'CSS 元件庫' }),
      who: 'daisyUI + Tailwind CSS',
      url: 'https://daisyui.com/',
      licence: 'MIT',
    },
    {
      what: pick({ en: '3D runtime', zh: '3D 執行環境' }),
      who: 'three.js, @react-three/fiber, @react-three/drei',
      url: 'https://threejs.org/',
      licence: 'MIT',
    },
    {
        what: pick({ en: 'AI auto-detect (optional)', zh: 'AI 自動偵測（可選）' }),
        who: 'DeepSeek API',
        url: 'https://api-docs.deepseek.com/',
        licence: pick({ en: 'Usage billed per token', zh: '按 token 計費' }),
      },
  ]

  return (
    <div className="h-full overflow-y-auto p-4">
      <div className="mx-auto max-w-2xl space-y-4">
        <h1 className="text-2xl font-bold">{t.attributions}</h1>

        <div className="overflow-x-auto">
          <table className="table table-sm">
            <thead>
              <tr>
                <th>{pick({ en: 'Used for', zh: '用途' })}</th>
                <th>{pick({ en: 'Author', zh: '作者' })}</th>
                <th>{pick({ en: 'Licence', zh: '授權' })}</th>
              </tr>
            </thead>
            <tbody>
              {rows.map((r) => (
                <tr key={r.url}>
                  <td>{r.what}</td>
                  <td>
                    <a className="link link-primary" href={r.url} target="_blank" rel="noreferrer">
                      {r.who}
                    </a>
                  </td>
                  <td className="whitespace-nowrap">{r.licence}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>

        <div className="alert alert-info text-sm">
          <p>{t.disclaimer}</p>
        </div>
        <p className="text-xs opacity-60">
          {pick({
            en: 'CC BY-SA assets keep the same share-alike licence. Colours and highlights were modified for this project.',
            zh: 'CC BY-SA 素材須沿用相同授權方式分享。本專案修改了顏色與高亮顯示。',
          })}
        </p>
      </div>
    </div>
  )
}
