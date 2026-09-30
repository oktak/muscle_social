import { useEffect, useMemo, useRef } from 'react'
import { useGLTF, OrbitControls } from '@react-three/drei'
import { useFrame, useThree, type ThreeEvent } from '@react-three/fiber'
import * as THREE from 'three'
import { symmetryKey } from '../data/catalog'

const HIGHLIGHT = new THREE.Color('#ff6a3d')
const EMISSIVE_ON = new THREE.Color('#4a1200')
const MODEL_HEIGHT = 2 // world units after normalising
const MODEL_WIDTH = 0.8 // rough arm span, used for camera fitting
const CLICK_SLOP = 6 // px — a drag this small counts as a tap

type Props = {
  /** lowercase substrings; a mesh is lit up when its symmetryKey contains one of them */
  needles: string[] | null
  onSelect: (meshName: string | null) => void
}

type Layout = { rotation: THREE.Euler; scale: number; offset: THREE.Vector3 }

/** Give every mesh its own material copy so recolouring one muscle does not change the rest. */
function prepare(scene: THREE.Object3D) {
  if (scene.userData.__prepared) return
  scene.traverse((o) => {
    const mesh = o as THREE.Mesh
    if (!mesh.isMesh) return
    mesh.material = Array.isArray(mesh.material)
      ? mesh.material.map((m) => m.clone())
      : (mesh.material as THREE.Material).clone()
    const m = mesh.material as THREE.MeshStandardMaterial
    if (m.color) mesh.userData.__color = m.color.clone()
    if (m.emissive) mesh.userData.__emissive = m.emissive.clone()
  })
  scene.userData.__prepared = true
}

/** No needles means "the whole model" (used for the framing maths). */
function isSelected(meshName: string, needles: string[] | null): boolean {
  if (!needles) return true
  const key = symmetryKey(meshName).toLowerCase()
  return needles.some((n) => key.includes(n))
}

/** Bounds of the matching meshes, measured in the model's own coordinate space.
 *  (`Box3.setFromObject` would use world matrices and count the group transform twice.) */
function boundsOf(scene: THREE.Object3D, needles: string[] | null): THREE.Box3 | null {
  const box = new THREE.Box3()
  let found = false
  scene.traverse((o) => {
    const mesh = o as THREE.Mesh
    if (!mesh.isMesh || !isSelected(mesh.name, needles)) return
    const g = mesh.geometry
    if (!g.boundingBox) g.computeBoundingBox()
    if (!g.boundingBox) return
    box.union(g.boundingBox.clone().applyMatrix4(mesh.matrix))
    found = true
  })
  return found ? box : null
}

/** Whatever orientation the asset ships in: longest axis becomes "up" (Y), body is centred. */
function computeLayout(scene: THREE.Object3D): Layout {
  const box = boundsOf(scene, null)
  const size = box ? box.getSize(new THREE.Vector3()) : new THREE.Vector3(1, 1, 1)
  const center = box ? box.getCenter(new THREE.Vector3()) : new THREE.Vector3()

  const longest = Math.max(size.x, size.y, size.z)
  const rotation =
    longest === size.x
      ? new THREE.Euler(0, 0, -Math.PI / 2) // X -> Y
      : longest === size.y
        ? new THREE.Euler(0, 0, 0)
        : new THREE.Euler(-Math.PI / 2, 0, 0) // Z -> Y

  const scale = longest > 0 ? MODEL_HEIGHT / longest : 1
  const offset = center
    .applyQuaternion(new THREE.Quaternion().setFromEuler(rotation))
    .multiplyScalar(-scale)
  return { rotation, scale, offset }
}

function paint(scene: THREE.Object3D, needles: string[] | null) {
  scene.traverse((o) => {
    const mesh = o as THREE.Mesh
    if (!mesh.isMesh) return
    const m = mesh.material as THREE.MeshStandardMaterial
    const hit = needles !== null && isSelected(mesh.name, needles)
    if (m.color && mesh.userData.__color) {
      m.color.copy(hit ? HIGHLIGHT : (mesh.userData.__color as THREE.Color))
    }
    if (m.emissive && mesh.userData.__emissive) {
      m.emissive.copy(hit ? EMISSIVE_ON : (mesh.userData.__emissive as THREE.Color))
    }
    m.needsUpdate = true
  })
}

export function AnatomyModel({ needles, onSelect }: Props) {
  const { scene } = useGLTF('/anatomy.glb', false, true)
  const down = useRef({ x: 0, y: 0 })

  const camera = useThree((s) => s.camera) as THREE.PerspectiveCamera
  const size = useThree((s) => s.size)
  const controls = useThree((s) => s.controls) as unknown as {
    target: THREE.Vector3
    update: () => void
  } | null

  useMemo(() => prepare(scene), [scene])
  const layout = useMemo(() => computeLayout(scene), [scene])

  /** Distance that frames the whole body inside the current canvas shape. */
  const fullBodyDistance = useMemo(() => {
    const aspect = size.width / Math.max(size.height, 1)
    const halfFov = ((camera.fov * Math.PI) / 180) / 2
    const forHeight = (MODEL_HEIGHT * 0.58) / Math.tan(halfFov)
    const forWidth = MODEL_WIDTH / 2 / (Math.tan(halfFov) * aspect)
    return Math.max(forHeight, forWidth, 1.2)
  }, [size, camera])

  // Camera goal: look at the picked muscle from a sensible distance, or frame the whole body.
  const goal = useRef(new THREE.Vector3())
  const goalDistance = useRef(fullBodyDistance)
  const live = useRef(false)

  useEffect(() => {
    if (!needles) {
      goal.current.set(0, 0, 0)
      goalDistance.current = fullBodyDistance
      live.current = true
      return
    }
    const box = boundsOf(scene, needles)
    if (!box) return
    const size3 = box.getSize(new THREE.Vector3())
    // world = position + rotation · (scale · local), matching the group transform below
    goal.current
      .copy(box.getCenter(new THREE.Vector3()))
      .applyQuaternion(new THREE.Quaternion().setFromEuler(layout.rotation))
      .multiplyScalar(layout.scale)
      .add(layout.offset)
    const extent = Math.max(size3.x, size3.y, size3.z) * layout.scale
    goalDistance.current = THREE.MathUtils.clamp(extent * 2.6, 0.45, MODEL_HEIGHT * 1.5)
    live.current = true
  }, [needles, scene, layout, fullBodyDistance])

  useEffect(() => {
    paint(scene, needles)
  }, [needles, scene])

  useFrame(() => {
    if (!live.current || !controls) return
    controls.target.lerp(goal.current, 0.12)

    // slide the camera along its current view direction toward the wanted distance
    const offset = camera.position.clone().sub(controls.target)
    const current = offset.length() || 1
    const next = current + (goalDistance.current - current) * 0.12
    camera.position.copy(controls.target).addScaledVector(offset, next / current)

    controls.update()
    if (
      controls.target.distanceTo(goal.current) < 0.01 &&
      Math.abs(current - goalDistance.current) < 0.01
    ) {
      live.current = false
    }
  })

  const handleDown = (e: ThreeEvent<PointerEvent>) => {
    down.current = { x: e.clientX, y: e.clientY }
  }

  const handleClick = (e: ThreeEvent<MouseEvent>) => {
    const moved = Math.hypot(e.clientX - down.current.x, e.clientY - down.current.y)
    if (moved > CLICK_SLOP) return // that was a rotate-drag, not a tap
    e.stopPropagation()
    onSelect(e.object.name || null)
  }

  return (
    <>
      <group
        position={layout.offset}
        rotation={layout.rotation}
        scale={layout.scale}
        onPointerDown={handleDown}
        onClick={handleClick}
      >
        <primitive object={scene} />
      </group>
      <OrbitControls
        makeDefault
        enableDamping
        dampingFactor={0.08}
        enablePan={false}
        minDistance={0.35}
        maxDistance={8}
      />
    </>
  )
}

// Warm up the download before the viewer is first shown.
useGLTF.preload('/anatomy.glb', false, true)

export { MODEL_HEIGHT }
