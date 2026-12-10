import { Suspense, useEffect, useMemo, useRef } from 'react';
import { Canvas, useFrame, useLoader } from '@react-three/fiber';
import { RoundedBox, ContactShadows, Environment, Lightformer } from '@react-three/drei';
import * as THREE from 'three';
import { asset } from '../content.js';

// The real app, in 3D: the setup screen behind, the overlay floating in front of it,
// both lit by the brand green. The pointer moves the camera a little; scrolling lifts the pair away.

const GREEN = '#3dd68c';
const FRAME = '#121a15';

function useScreenTexture(path) {
  const tex = useLoader(THREE.TextureLoader, asset(path));
  tex.colorSpace = THREE.SRGBColorSpace;
  tex.anisotropy = 8;
  return tex;
}

function AppWindow({ path, width, height, ...props }) {
  const tex = useScreenTexture(path);
  return (
    <group {...props}>
      <RoundedBox args={[width + 0.08, height + 0.08, 0.06]} radius={0.05} smoothness={6}>
        <meshPhysicalMaterial color={FRAME} roughness={0.35} metalness={0.2} clearcoat={1} clearcoatRoughness={0.25} />
      </RoundedBox>
      <mesh position={[0, 0, 0.032]}>
        <planeGeometry args={[width, height]} />
        <meshBasicMaterial map={tex} toneMapped={false} />
      </mesh>
    </group>
  );
}

// a soft disc of green light behind the windows
function Glow() {
  const material = useMemo(
    () =>
      new THREE.ShaderMaterial({
        transparent: true,
        depthWrite: false,
        blending: THREE.AdditiveBlending,
        uniforms: { uColor: { value: new THREE.Color(GREEN) }, uTime: { value: 0 } },
        vertexShader: 'varying vec2 vUv; void main(){ vUv = uv; gl_Position = projectionMatrix * modelViewMatrix * vec4(position,1.0); }',
        fragmentShader: `
          varying vec2 vUv; uniform vec3 uColor; uniform float uTime;
          void main(){
            vec2 p = vUv - 0.5;
            float d = length(p * vec2(1.0, 1.25));
            float pulse = 0.9 + 0.1 * sin(uTime * 0.6);
            float a = smoothstep(0.5, 0.0, d) * 0.55 * pulse;
            gl_FragColor = vec4(uColor * a, a);
          }`,
      }),
    []
  );
  useFrame((_, dt) => {
    material.uniforms.uTime.value += dt;
  });
  return (
    <mesh position={[0.2, 0.1, -2.2]} material={material}>
      <planeGeometry args={[9, 7]} />
    </mesh>
  );
}

function Rig({ still }) {
  const group = useRef(null);
  const overlay = useRef(null);
  useFrame((state, dt) => {
    const g = group.current;
    if (!g) return;
    const k = Math.min(1, dt * 3);
    const scroll = window.innerHeight > 0 ? Math.min(1, window.scrollY / window.innerHeight) : 0;
    const px = still ? 0 : state.pointer.x;
    const py = still ? 0 : state.pointer.y;
    g.rotation.y += (-0.32 + px * 0.16 - g.rotation.y) * k;
    g.rotation.x += (0.06 - py * 0.08 + scroll * 0.25 - g.rotation.x) * k;
    g.position.y += (scroll * 0.9 - g.position.y) * k;
    if (overlay.current && !still) {
      const t = state.clock.elapsedTime;
      overlay.current.position.y = -0.12 + Math.sin(t * 0.9) * 0.06;
      overlay.current.rotation.z = Math.sin(t * 0.5) * 0.012;
    }
  });
  return (
    <group ref={group}>
      <AppWindow path="img/setup.png" width={1.56} height={2} position={[-1.3, 0.2, -0.9]} rotation={[0, 0.2, 0]} />
      <group ref={overlay} position={[0.28, -0.12, 0.25]}>
        <AppWindow path="img/overlay.png" width={2.3} height={2.09} />
      </group>
    </group>
  );
}

// mounts only once the screenshots have loaded, so the still image hands over without a gap
function Ready({ onReady }) {
  useEffect(() => {
    onReady?.();
  }, [onReady]);
  return null;
}

export default function HeroScene({ still = false, onReady, onLost }) {
  return (
    <Canvas
      className="scene"
      dpr={[1, 2]}
      camera={{ position: [0, 0, 5.9], fov: 32 }}
      gl={{ antialias: true, alpha: true, powerPreference: 'high-performance' }}
      frameloop={still ? 'demand' : 'always'}
      onCreated={({ gl }) => {
        // a shader the GPU rejects, or a lost context, hands back to the still screenshot
        gl.debug.onShaderError = () => onLost?.();
        gl.domElement.addEventListener('webglcontextlost', () => onLost?.());
      }}
      aria-hidden="true"
    >
      <ambientLight intensity={0.4} />
      <directionalLight position={[3, 4, 5]} intensity={1.2} />
      <Environment resolution={128}>
        <Lightformer form="rect" intensity={2.5} color={GREEN} position={[-4, 2, 3]} scale={[4, 6, 1]} />
        <Lightformer form="rect" intensity={1.5} color="#f4f7f5" position={[4, 3, 4]} scale={[3, 3, 1]} />
      </Environment>
      <Glow />
      <Suspense fallback={null}>
        <Rig still={still} />
        <Ready onReady={onReady} />
      </Suspense>
      <ContactShadows position={[0, -1.6, 0]} opacity={0.5} scale={8} blur={2.6} far={3} color="#000000" />
    </Canvas>
  );
}
