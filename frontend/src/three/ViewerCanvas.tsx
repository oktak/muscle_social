import { Suspense, useMemo } from 'react'
import { Canvas } from '@react-three/fiber'
import { useProgress } from '@react-three/drei'
import { AnatomyModel } from './AnatomyModel'
import { useLang } from '../i18n/LangContext'

type Props = {
  /** lowercase substrings that light up matching meshes */
  needles: string[] | null
  onSelect: (meshName: string | null) => void
}

function supportsWebGL(): boolean {
  try {
    const c = document.createElement('canvas')
    return !!(window.WebGLRenderingContext && (c.getContext('webgl2') || c.getContext('webgl')))
  } catch {
    return false
  }
}

function LoadingBar() {
  const { progress, active } = useProgress()
  const { t } = useLang()
  if (!active) return null
  return (
    <div className="pointer-events-none absolute inset-0 z-10 grid place-content-center gap-3 bg-base-100/80">
      <progress className="progress progress-primary w-56" value={progress} max={100} />
      <p className="text-sm opacity-70">{t.loadingModel}</p>
    </div>
  )
}

export function ViewerCanvas({ needles, onSelect }: Props) {
  const { t } = useLang()
  const ok = useMemo(supportsWebGL, [])

  if (!ok) {
    return (
      <div className="grid h-full place-content-center p-6 text-center">
        <p className="max-w-sm">{t.webglError}</p>
      </div>
    )
  }

  return (
    <div className="canvas-box">
      <LoadingBar />
      <Canvas
        dpr={[1, 1.75]}
        camera={{ position: [0, 0, 3.2], fov: 40 }}
        gl={{ antialias: true, alpha: true }}
        onPointerMissed={() => onSelect(null)}
      >
        <ambientLight intensity={1.1} />
        <hemisphereLight args={['#ffffff', '#8a8a8a', 0.7]} />
        <directionalLight position={[3, 5, 4]} intensity={1.6} />
        <directionalLight position={[-4, 2, -3]} intensity={0.6} />
        <Suspense fallback={null}>
          <AnatomyModel needles={needles} onSelect={onSelect} />
        </Suspense>
      </Canvas>
    </div>
  )
}
