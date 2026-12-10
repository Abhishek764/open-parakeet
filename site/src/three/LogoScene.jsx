import { useMemo, useRef } from 'react';
import { Canvas, useFrame } from '@react-three/fiber';
import { Environment, Lightformer, PresentationControls, ContactShadows } from '@react-three/drei';
import * as THREE from 'three';
import { SVGLoader } from 'three/examples/jsm/loaders/SVGLoader.js';
import { LOGO_PATHS } from '../ui/Logo.jsx';

// The brand mark as a solid object: the P and its yellow beak extruded, drag to turn it.

const GREEN = '#3dd68c';
const BEAK = '#f5c542';

function useLogoGeometry() {
  return useMemo(() => {
    const svg = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256">
      <path data-part="body" d="${LOGO_PATHS.stem}"/>
      <path data-part="body" fill-rule="evenodd" d="${LOGO_PATHS.head}"/>
      <path data-part="beak" d="${LOGO_PATHS.beak}"/>
    </svg>`;
    const { paths } = new SVGLoader().parse(svg);
    const settings = { depth: 34, bevelEnabled: true, bevelThickness: 5, bevelSize: 3.5, bevelSegments: 8, curveSegments: 64 };
    const parts = paths.map((p) => {
      const beak = p.userData.node.getAttribute('data-part') === 'beak';
      const geo = new THREE.ExtrudeGeometry(SVGLoader.createShapes(p), { ...settings, depth: beak ? 26 : settings.depth });
      return { geo, beak };
    });
    // centre the whole mark on the origin
    const box = new THREE.Box3();
    parts.forEach(({ geo }) => {
      geo.computeBoundingBox();
      box.union(geo.boundingBox);
    });
    const c = box.getCenter(new THREE.Vector3());
    parts.forEach(({ geo }) => geo.translate(-c.x, -c.y, -c.z));
    return parts;
  }, []);
}

function Mark({ still }) {
  const parts = useLogoGeometry();
  const spin = useRef(null);
  useFrame((state) => {
    if (still || !spin.current) return;
    const t = state.clock.elapsedTime;
    spin.current.rotation.y = Math.sin(t * 0.45) * 0.55;
    spin.current.position.y = Math.sin(t * 0.8) * 0.06;
  });
  return (
    <group ref={spin}>
      <group scale={[0.0125, -0.0125, 0.0125]}>
        {parts.map(({ geo, beak }, i) => (
          <mesh key={i} geometry={geo} castShadow>
            <meshPhysicalMaterial
              color={beak ? BEAK : GREEN}
              roughness={0.22}
              metalness={0.15}
              clearcoat={1}
              clearcoatRoughness={0.12}
              sheen={0.4}
            />
          </mesh>
        ))}
      </group>
    </group>
  );
}

export default function LogoScene({ still = false, active = true, onReady, onLost }) {
  return (
    <Canvas
      className="scene"
      dpr={[1, 2]}
      camera={{ position: [0, 0, 6], fov: 30 }}
      gl={{ antialias: true, alpha: true }}
      frameloop={still || !active ? 'demand' : 'always'}
      onCreated={({ gl }) => {
        gl.debug.onShaderError = () => onLost?.();
        gl.domElement.addEventListener('webglcontextlost', () => onLost?.());
        onReady?.();
      }}
      aria-hidden="true"
    >
      <ambientLight intensity={0.35} />
      <directionalLight position={[2, 4, 6]} intensity={1.4} />
      <Environment resolution={256}>
        <Lightformer form="rect" intensity={4} color="#f4f7f5" position={[0, 4, 4]} scale={[6, 1.2, 1]} />
        <Lightformer form="rect" intensity={2} color={GREEN} position={[-5, 0, 2]} scale={[2, 6, 1]} />
        <Lightformer form="circle" intensity={2.5} color={BEAK} position={[5, -1, 3]} scale={2} />
      </Environment>
      <PresentationControls global={false} cursor snap speed={1.4} polar={[-0.35, 0.35]} azimuth={[-0.9, 0.9]}>
        <Mark still={still} />
      </PresentationControls>
      <ContactShadows position={[0, -1.75, 0]} opacity={0.45} scale={6} blur={2.8} far={3} color="#000000" />
    </Canvas>
  );
}
