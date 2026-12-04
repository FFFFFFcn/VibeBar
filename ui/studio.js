(() => {
  'use strict';

  // =========================================================================
  // 1. CANONICAL BRAND MARK GEOMETRY (Gemini & OpenAI)
  // =========================================================================
  const ICON_PATHS = {
    antigravity:
      'M20.616 10.835a14.147 14.147 0 01-4.45-3.001 14.111 14.111 0 01-3.678-6.452.503.503 0 00-.975 0 14.134 14.134 0 01-3.679 6.452 14.155 14.155 0 01-4.45 3.001c-.65.28-1.318.505-2.002.678a.502.502 0 000 .975c.684.172 1.35.397 2.002.677a14.147 14.147 0 014.45 3.001 14.112 14.112 0 013.679 6.453.502.502 0 00.975 0c.172-.685.397-1.351.677-2.003a14.145 14.145 0 013.001-4.45 14.113 14.113 0 016.453-3.678.503.503 0 000-.975 13.245 13.245 0 01-2.003-.678z',
    codex:
      'M22.2819 9.8211a5.9847 5.9847 0 0 0-.5157-4.9108 6.0462 6.0462 0 0 0-6.5098-2.9A6.0651 6.0651 0 0 0 4.9807 4.1818a5.9847 5.9847 0 0 0-3.9977 2.9 6.0462 6.0462 0 0 0 .7427 7.0966 5.98 5.98 0 0 0 .511 4.9107 6.051 6.051 0 0 0 6.5146 2.9001A5.9847 5.9847 0 0 0 13.2599 24a6.0557 6.0557 0 0 0 5.7718-4.2058 5.9894 5.9894 0 0 0 3.9977-2.9001 6.0557 6.0557 0 0 0-.7475-7.0729zm-9.022 12.6081a4.4755 4.4755 0 0 1-2.8764-1.0408l.1419-.0804 4.7783-2.7582a.7948.7948 0 0 0 .3927-.6813v-6.7369l2.02 1.1686a.071.071 0 0 1 .038.052v5.5826a4.504 4.504 0 0 1-4.4945 4.4944zm-9.6607-4.1254a4.4708 4.4708 0 0 1-.5346-3.0137l.142.0852 4.783 2.7582a.7712.7712 0 0 0 .7806 0l5.8428-3.3685v2.3324a.0804.0804 0 0 1-.0332.0615L9.74 19.9502a4.4992 4.4992 0 0 1-6.1408-1.6464zM2.3408 7.8956a4.485 4.485 0 0 1 2.3655-1.9728V11.6a.7664.7664 0 0 0 .3879.6765l5.8144 3.3543-2.0201 1.1685a.0757.0757 0 0 1-.071 0l-4.8303-2.7865A4.504 4.504 0 0 1 2.3408 7.872zm16.5963 3.8558L13.1038 8.364 15.1192 7.2a.0757.0757 0 0 1 .071 0l4.8303 2.7913a4.4944 4.4944 0 0 1-.6765 8.1042v-5.6772a.79.79 0 0 0-.407-.667zm2.0107-3.0231l-.142-.0852-4.7735-2.7818a.7759.7759 0 0 0-.7854 0L9.409 9.2297V6.8974a.0662.0662 0 0 1 .0284-.0615l4.8303-2.7866a4.4992 4.4992 0 0 1 6.6802 4.66zM8.3065 12.863l-2.02-1.1638a.0804.0804 0 0 1-.038-.0567V6.0742a4.4992 4.4992 0 0 1 7.3757-3.4537l-.142.0805L8.704 5.459a.7948.7948 0 0 0-.3927.6813zm1.0976-2.3654l2.602-1.4998 2.6069 1.4998v2.9994l-2.5974 1.4997-2.6067-1.4997Z',
  };

  const AGENTS = [
    { id: 'antigravity', signature: 0, accent: [0.66, 0.82, 1.0] },
    { id: 'codex',       signature: 1, accent: [0.74, 0.96, 0.86] },
  ];

  // Strictly 5 locally-observable states (no unobservable Waiting state)
  const STATES = ['idle', 'thinking', 'working', 'done', 'error'];
  const STATE_TITLE = {
    idle: 'Idle',
    thinking: 'Thinking',
    working: 'Working',
    done: 'Done',
    error: 'Exhausted',
  };

  // =========================================================================
  // 2. UNIFIED 3D SCULPTURE + ORBITAL QUOTA RINGS + COMETS + ACCRETION STREAM
  //    Layers encoded in aMeta.x:
  //      0/1 = 3D SDF Volumetric Pixel Icon (front + back relief shells)
  //      2   = 7D Outer Quota Orbital Particle Ring (120 pixels, r=1.24)
  //      3   = 5H Inner Quota Orbital Particle Ring (88 pixels, r=1.09)
  //      4   = 360° Session Momentum Accretion Stream (180 particles)
  //      5   = Dedicated Orbital Recharge Tide Comets (7D r=1.32 & 5H r=1.01)
  //      6   = 12 o'clock Horological Reset Gate Anchor
  // =========================================================================
  function buildUnifiedSculptureGeometry(agentId) {
    const RES = 192;
    const off = document.createElement('canvas');
    off.width = RES;
    off.height = RES;
    const ctx = off.getContext('2d', { willReadFrequently: true });
    ctx.clearRect(0, 0, RES, RES);

    const pad = 26;
    const scale = (RES - pad * 2) / 24;
    ctx.save();
    ctx.translate(pad, pad);
    ctx.scale(scale, scale);
    ctx.fillStyle = '#ffffff';
    ctx.fill(new Path2D(ICON_PATHS[agentId]));
    ctx.restore();

    const img = ctx.getImageData(0, 0, RES, RES).data;
    const dist = new Float32Array(RES * RES);
    const INF = 1e6;
    for (let i = 0; i < RES * RES; i++) {
      dist[i] = img[i * 4 + 3] > 96 ? INF : 0;
    }

    for (let y = 1; y < RES - 1; y++) {
      const row = y * RES;
      for (let x = 1; x < RES - 1; x++) {
        const idx = row + x;
        if (dist[idx] === 0) continue;
        let d = dist[idx];
        d = Math.min(d, dist[idx - 1] + 1.0);
        d = Math.min(d, dist[idx - RES] + 1.0);
        d = Math.min(d, dist[idx - RES - 1] + 1.414);
        d = Math.min(d, dist[idx - RES + 1] + 1.414);
        dist[idx] = d;
      }
    }
    let maxDist = 1.0;
    for (let y = RES - 2; y >= 1; y--) {
      const row = y * RES;
      for (let x = RES - 2; x >= 1; x--) {
        const idx = row + x;
        if (dist[idx] === 0) continue;
        let d = dist[idx];
        d = Math.min(d, dist[idx + 1] + 1.0);
        d = Math.min(d, dist[idx + RES] + 1.0);
        d = Math.min(d, dist[idx + RES + 1] + 1.414);
        d = Math.min(d, dist[idx + RES - 1] + 1.414);
        dist[idx] = d;
        if (d > maxDist) maxDist = d;
      }
    }

    const positions = [];
    const normals = [];
    const meta = [];

    function sampleDist(u, v) {
      const x = Math.max(0, Math.min(RES - 1, Math.round(u * (RES - 1))));
      const y = Math.max(0, Math.min(RES - 1, Math.round((1 - v) * (RES - 1))));
      return dist[y * RES + x] / maxDist;
    }

    // Layer 0 & 1: 52x52 3D Volumetric Pixel Brand Sculpture
    const GRID = 52;
    const ICON_SCALE = 0.88;
    for (let gy = 0; gy < GRID; gy++) {
      for (let gx = 0; gx < GRID; gx++) {
        const u = (gx + 0.5) / GRID;
        const v = (gy + 0.5) / GRID;
        const sdf = sampleDist(u, v);
        if (sdf <= 0.001) continue;

        const px = (u - 0.5) * 2.0 * ICON_SCALE;
        const py = (v - 0.5) * 2.0 * ICON_SCALE;
        const r = Math.hypot(px, py) / ICON_SCALE;
        const ang = Math.atan2(py, px);
        const thickness = 0.30 * Math.pow(sdf, 0.52);

        const eps = 1.5 / RES;
        const gxD = (sampleDist(u + eps, v) - sampleDist(u - eps, v)) * 2.4;
        const gyD = (sampleDist(u, v + eps) - sampleDist(u, v - eps)) * 2.4;
        const seed = Math.abs(Math.sin(gx * 12.9898 + gy * 78.233) * 43758.5453) % 1;
        const nLen = Math.hypot(-gxD, -gyD, 0.85) || 1;

        positions.push(px, py, thickness);
        normals.push(-gxD / nLen, -gyD / nLen, 0.85 / nLen);
        meta.push(0.0, Math.min(1.0, r), (ang + Math.PI) / (Math.PI * 2), seed);

        if (thickness > 0.07) {
          positions.push(px, py, -thickness);
          normals.push(-gxD / nLen, -gyD / nLen, -0.85 / nLen);
          meta.push(1.0, Math.min(1.0, r), (ang + Math.PI) / (Math.PI * 2), seed);
        }
      }
    }

    // Layer 2: 7D Weekly Quota Outer Orbital Ring (120 pixels)
    const RING_7D = 120;
    const R_7D = 1.24;
    for (let i = 0; i < RING_7D; i++) {
      const frac = i / RING_7D;
      const theta = Math.PI * 0.5 - frac * Math.PI * 2.0;
      positions.push(Math.cos(theta) * R_7D, Math.sin(theta) * R_7D, 0.0);
      normals.push(Math.cos(theta), Math.sin(theta), 0.35);
      meta.push(2.0, frac, i % 15 === 0 ? 1.0 : 0.0, (i * 0.6180339) % 1);
    }

    // Layer 3: 5H Window Quota Inner Orbital Ring (88 pixels)
    const RING_5H = 88;
    const R_5H = 1.09;
    for (let i = 0; i < RING_5H; i++) {
      const frac = i / RING_5H;
      const theta = Math.PI * 0.5 - frac * Math.PI * 2.0;
      positions.push(Math.cos(theta) * R_5H, Math.sin(theta) * R_5H, 0.02);
      normals.push(Math.cos(theta), Math.sin(theta), 0.4);
      meta.push(3.0, frac, i % 11 === 0 ? 1.0 : 0.0, (i * 0.7548776) % 1);
    }

    // Layer 4: 360° Session Momentum Accretion Stream (180 particles, uncorrelated R2 quasirandom)
    const STREAM_COUNT = 180;
    for (let i = 0; i < STREAM_COUNT; i++) {
      const seed = (i * 0.7548776662) % 1;
      const laneAngle = ((i * 0.5698402909) % 1) * Math.PI * 2.0;
      const zBias = ((i * 0.4301597090) % 1) * 2.0 - 1.0;
      positions.push(Math.cos(laneAngle), Math.sin(laneAngle), zBias * 0.45);
      normals.push(Math.cos(laneAngle), Math.sin(laneAngle), zBias);
      meta.push(4.0, seed, laneAngle / (Math.PI * 2), (i * 0.27182818) % 1);
    }

    // Layer 5: Dedicated Orbital Recharge Tide Comets (7D Outer r=1.32 + 5H Inner r=1.01)
    const COMET_PARTICLES = 32;
    for (let ringIdx = 0; ringIdx < 2; ringIdx++) {
      for (let i = 0; i < COMET_PARTICLES; i++) {
        const tailFrac = i / (COMET_PARTICLES - 1);
        const radialJitter = ((i * 0.7548776662) % 1) * 2.0 - 1.0;
        positions.push(0.0, 0.0, 0.04);
        normals.push(0.0, 0.0, 1.0);
        meta.push(5.0, tailFrac, ringIdx, radialJitter);
      }
    }

    // Layer 6: 12 o'clock Horological Reset Gate Anchor
    const gateRadii = [1.00, 1.05, 1.16, 1.24, 1.31, 1.36];
    for (let i = 0; i < gateRadii.length; i++) {
      positions.push(0.0, gateRadii[i], 0.03);
      normals.push(0.0, 1.0, 0.5);
      meta.push(6.0, i / (gateRadii.length - 1), 0.0, 0.0);
    }

    const geom = new THREE.BufferGeometry();
    geom.setAttribute('position', new THREE.Float32BufferAttribute(positions, 3));
    geom.setAttribute('aNormal', new THREE.Float32BufferAttribute(normals, 3));
    geom.setAttribute('aMeta', new THREE.Float32BufferAttribute(meta, 4));
    return geom;
  }

  // =========================================================================
  // 3. UNIFIED 5-STATE GLSL SHADER (NO WAITING STATE)
  // =========================================================================
  const VERT_SHADER = /* glsl */ `
    attribute vec3 aNormal;
    attribute vec4 aMeta;

    uniform float uTime;
    uniform float uDpr;
    uniform float uScalePx;
    uniform float uSignature;
    uniform float uDonePulse;
    uniform float uLightMode;

    uniform float uWeeklyPct;
    uniform float uFivePct;
    uniform float uWeeklyResetProg;
    uniform float uFiveResetProg;
    uniform float uBloomPass;

    uniform vec3 uW012; // idle, thinking, working
    uniform vec2 uW34;  // done, error

    varying float vLum;
    varying float vAccent;
    varying float vError;
    varying float vDone;
    varying float vRingCoral;
    varying float vComet;
    varying float vAlpha;

    mat2 rot2(float a) {
      float s = sin(a), c = cos(a);
      return mat2(c, -s, s, c);
    }

    void main() {
      float wIdle  = uW012.x;
      float wThink = uW012.y;
      float wWork  = uW012.z;
      float wDone  = uW34.x;
      float wErr   = uW34.y;

      float layer = aMeta.x;
      float t = uTime + uSignature * 2.1;

      vec3 p = position;
      vec3 n = aNormal;

      float lum = 0.8;
      float alpha = 1.0;
      float sizeMult = 1.0;
      float accentAmt = 0.0;
      float ringCoral = 0.0;
      float cometAmt = 0.0;

      float rotY = sin(t * 0.48) * (0.26 * wIdle + 0.38 * wWork + 0.44 * wThink + 0.16 * wDone + 0.14 * wErr);
      float rotX = cos(t * 0.36) * (0.11 * wIdle + 0.16 * wWork + 0.20 * wThink + 0.09 * wDone + 0.08 * wErr);

      if (layer < 1.5) {
        // 3D Volumetric Pixel Brand Sculpture
        float rNorm = aMeta.y;
        float seed  = aMeta.w;
        float waveLum = 0.0;

        if (wIdle > 0.001) {
          p *= (1.0 + sin(t * 0.92) * 0.016 * wIdle);
        }
        if (wWork > 0.001) {
          float ripple = sin(rNorm * 14.0 - t * 4.5) * 0.55
                       + sin(p.x * 7.2 + p.y * 5.8 - t * 3.7) * 0.45;
          float crest = smoothstep(-0.2, 0.95, ripple);
          p += n * (ripple * 0.072 * wWork);
          p *= (1.0 + 0.028 * sin(t * 3.1 - rNorm * 2.8) * wWork);
          waveLum += crest * 0.52 * wWork;
          sizeMult += crest * 0.24 * wWork;
        }
        if (wThink > 0.001) {
          float twist = p.y * 0.40 * sin(t * 1.15) * wThink;
          p.xz = rot2(twist) * p.xz;
          n.xz = rot2(twist) * n.xz;
          float drapeMask = smoothstep(0.45, -0.85, p.y) * 0.78 + 0.22;
          p.z += sin(p.x * 6.0 + t * 2.2) * cos(p.z * 4.2 + t * 1.6) * 0.09 * drapeMask * wThink;
          float scanY = sin(t * 1.35) * 0.82;
          float scanBand = exp(-pow((p.y - scanY) * 3.8, 2.0));
          waveLum += scanBand * 0.55 * wThink;
          sizeMult += scanBand * 0.22 * wThink;
        }
        if (wDone > 0.001 || uDonePulse > 0.001) {
          float ringR = uDonePulse * 1.4;
          float shock = exp(-pow((rNorm - ringR) * 5.2, 2.0));
          float strength = max(wDone * 0.65, uDonePulse > 0.01 ? (1.0 - uDonePulse) : 0.0);
          p += n * (shock * 0.095 * strength);
          waveLum += shock * 0.72 * strength;
          sizeMult += shock * 0.34 * strength;
        }
        if (wErr > 0.001) {
          float qTime = floor(uTime * 14.0);
          float band = step(0.76, fract(sin(floor(p.y * 13.0) * 43.1 + qTime * 7.3) * 193.7));
          float jitter = (fract(sin(seed * 91.3 + qTime * 11.7) * 412.3) - 0.5) * 0.085;
          p.x += jitter * (0.35 + band * 1.4) * wErr;
          p.z += jitter * 0.45 * wErr;
          waveLum += (0.22 + 0.34 * sin(t * 4.8 + seed * 6.28)) * wErr;
        }

        p.xz = rot2(rotY) * p.xz;
        n.xz = rot2(rotY) * n.xz;
        p.yz = rot2(rotX) * p.yz;
        n.yz = rot2(rotX) * n.yz;

        float lightAng = t * (0.45 * wIdle + 0.95 * wWork + 0.72 * wThink + 0.3 * wErr);
        vec3 lightDir = normalize(vec3(cos(lightAng) * 0.85, 0.36, sin(lightAng) * 0.55 + 0.65));
        float ndl = dot(normalize(n), lightDir);
        float moonShade = smoothstep(-0.34, 0.56, ndl);
        float fullShade = smoothstep(-0.65, 0.65, ndl) * 0.65 + 0.35;
        float baseLight = mix(fullShade, moonShade, wIdle * 0.82);

        float depthFade = smoothstep(-0.65, 0.40, p.z);
        lum = clamp(baseLight * (0.30 + 0.70 * depthFade) + waveLum, 0.14, 1.0);
        alpha = 0.25 + 0.75 * depthFade;
        sizeMult *= (0.78 + 0.38 * depthFade);
        accentAmt = clamp(waveLum * 1.15 * (wWork + wThink * 0.7), 0.0, 1.0);

      } else if (layer < 3.5) {
        // Dual Orbital Quota Rings (7D Outer & 5H Inner)
        float is5H = step(2.5, layer);
        float frac = aMeta.y;
        float isMajor = aMeta.z;

        float quotaPct = mix(uWeeklyPct, uFivePct, is5H);
        float hasData = step(0.0, quotaPct);
        float qClamped = clamp(quotaPct, 0.0, 1.0);

        p.xz = rot2(rotY * 0.36) * p.xz;
        p.yz = rot2(rotX * 0.36) * p.yz;

        float edgeDist = abs(frac - qClamped);
        float isEdge = exp(-pow(edgeDist * 55.0, 2.0)) * hasData * step(0.01, qClamped);
        float isLit = step(frac, qClamped) * hasData;

        float arcWave = 0.5 + 0.5 * sin(frac * 24.0 - t * (3.2 + is5H * 1.6));
        if (isLit > 0.5 && wWork > 0.01) {
          p.z += arcWave * 0.025 * wWork;
        }

        float isLow = step(qClamped, 0.205) * hasData;
        ringCoral = isLow * (isLit + isEdge * 1.2);

        float dormantAlpha = 0.12 + 0.09 * isMajor;
        float activeAlpha = mix(0.76, 0.94, is5H) + 0.12 * arcWave * wWork;
        alpha = mix(dormantAlpha, activeAlpha, isLit);
        alpha = max(alpha, isEdge * 1.0);

        if (is5H > 0.5 && hasData > 0.5 && qClamped < 0.01) {
          float dash = step(0.5, fract(frac * 18.0 - uTime * 0.12));
          alpha = max(alpha, dash * 0.44);
          ringCoral = max(ringCoral, dash * 0.92);
        }

        lum = clamp(0.52 + 0.44 * isLit + 0.35 * isEdge, 0.28, 1.0);
        sizeMult = mix(0.78, 0.68, is5H) + 0.18 * isMajor + 0.38 * isEdge;
        accentAmt = isEdge * 0.55 * (1.0 - ringCoral);

      } else if (layer < 4.5) {
        // 360° Session Momentum Accretion Stream
        float seed = aMeta.y;
        float baseAng = aMeta.z * 6.2831853;
        float speedSeed = 0.65 + 0.70 * aMeta.w;

        float flowPhase = fract(seed + uTime * 0.22 * speedSeed);
        float workR = mix(1.16, 0.18, pow(flowPhase, 0.85));
        float workAng = baseAng + flowPhase * 2.4 + uTime * 0.35;
        vec3 pWork = vec3(
          cos(workAng) * workR,
          sin(workAng) * workR,
          sin(flowPhase * 6.283 + seed * 6.28) * 0.24 * (1.0 - flowPhase)
        );
        float workAlpha = sin(flowPhase * 3.14159) * 0.68;

        float ringSign = seed > 0.5 ? 1.0 : -1.0;
        float thinkAng = baseAng + uTime * 0.55 * ringSign;
        float thinkR = 0.92 + 0.14 * sin(seed * 19.0 + uTime);
        vec3 pThink = vec3(cos(thinkAng) * thinkR, sin(thinkAng) * thinkR * 0.42, sin(thinkAng) * thinkR * 0.88);
        pThink.xy = rot2(ringSign * 0.58) * pThink.xy;
        float thinkAlpha = 0.46 * (0.45 + 0.55 * smoothstep(-0.6, 0.8, pThink.z));

        float doneR = 0.45 + uDonePulse * 1.15 + seed * 0.25;
        vec3 pDone = vec3(cos(baseAng) * doneR, sin(baseAng) * doneR, (seed - 0.5) * 0.25);
        float doneAlpha = (1.0 - uDonePulse) * 0.65;

        float idleAng = baseAng + uTime * 0.05;
        float idleR = 1.34 + 0.16 * sin(seed * 17.0);
        vec3 pIdle = vec3(cos(idleAng) * idleR, sin(idleAng) * idleR, (seed - 0.5) * 0.4);
        float idleAlpha = 0.09 * (0.5 + 0.5 * sin(uTime * 0.8 + seed * 6.28));

        float qT = floor(uTime * 11.0);
        float jx = (fract(sin(seed * 121.7 + qT * 5.3) * 432.1) - 0.5) * 0.22;
        vec3 pErr = vec3(cos(baseAng) * 1.05 + jx, sin(baseAng) * 1.05, (seed - 0.5) * 0.3);
        float errAlpha = 0.34 * step(0.45, fract(seed * 7.1 + qT * 0.17));

        p = pIdle * wIdle + pThink * wThink + pWork * wWork + pDone * wDone + pErr * wErr;
        alpha = idleAlpha * wIdle + thinkAlpha * wThink + workAlpha * wWork + doneAlpha * wDone + errAlpha * wErr;
        lum = 0.72 + 0.28 * sin(uTime * 2.5 + seed * 12.0);
        sizeMult = 0.56 + 0.26 * (wWork + wThink);
        accentAmt = (wWork * 0.7 + wThink * 0.5);

      } else if (layer < 5.5) {
        // Dedicated Orbital Recharge Tide Comets (7D r=1.32, 5H r=1.01)
        float tailFrac = aMeta.y;
        float is5H = step(0.5, aMeta.z);
        float rJitter = aMeta.w;

        float resetProg = mix(uWeeklyResetProg, uFiveResetProg, is5H);
        float hasReset = step(0.0, resetProg);

        float wakeFlow = tailFrac > 0.06
          ? fract(tailFrac + uTime * (0.42 + 0.18 * is5H))
          : tailFrac;
        float isHead = 1.0 - smoothstep(0.0, 0.08, tailFrac);

        float arcSpan = 0.14 + 0.06 * clamp(resetProg, 0.0, 1.0);
        float curFrac = fract(resetProg - wakeFlow * arcSpan);
        float theta = 1.5707963 - curFrac * 6.2831853;

        float baseR = mix(1.32, 1.01, is5H);
        float spread = rJitter * (0.008 + 0.036 * pow(wakeFlow, 1.3)) * (1.0 - isHead);
        float rad = baseR + spread;
        float zOff = 0.05 + sin(wakeFlow * 9.0 - uTime * 4.0) * 0.025 * (1.0 - isHead);

        p = vec3(cos(theta) * rad, sin(theta) * rad, zOff);
        p.xz = rot2(rotY * 0.36) * p.xz;
        p.yz = rot2(rotX * 0.36) * p.yz;

        float headPulse = 0.84 + 0.16 * sin(uTime * 3.2 + is5H * 2.1);
        float wakeFade = pow(1.0 - wakeFlow, 1.55);
        alpha = hasReset * mix(wakeFade * 0.88, 1.0, isHead);
        lum = mix(0.65 + 0.35 * wakeFade, 1.0, isHead);
        sizeMult = mix(0.45 + 0.55 * wakeFade, 1.55 * headPulse, isHead);
        cometAmt = mix(0.95, 0.65, isHead);

      } else {
        // 12 o'clock Horological Reset Gate
        p.xz = rot2(rotY * 0.36) * p.xz;
        p.yz = rot2(rotX * 0.36) * p.yz;
        alpha = 0.42;
        lum = 0.85;
        sizeMult = 0.58;
        cometAmt = 0.45;
      }

      vec4 mvPos = modelViewMatrix * vec4(p, 1.0);
      gl_Position = projectionMatrix * mvPos;
      float basePt = max(1.6, uScalePx * sizeMult * uDpr * (3.45 / max(1.2, -mvPos.z)));
      float bloomScale = mix(1.0, 2.95 + 0.95 * clamp(cometAmt, 0.0, 1.0), uBloomPass);
      gl_PointSize = basePt * bloomScale;

      vLum = lum;
      vAccent = clamp(accentAmt, 0.0, 1.0);
      vError = wErr;
      vDone = max(wDone, uDonePulse > 0.01 ? (1.0 - uDonePulse) : 0.0);
      vRingCoral = clamp(ringCoral, 0.0, 1.0);
      vComet = clamp(cometAmt, 0.0, 1.0);
      vAlpha = clamp(alpha, 0.0, 1.0);
    }
  `;

  const FRAG_SHADER = /* glsl */ `
    precision highp float;

    uniform vec3 uBrandAccent;
    uniform float uLightMode;
    uniform float uOffline;
    uniform float uBloomPass;

    varying float vLum;
    varying float vAccent;
    varying float vError;
    varying float vDone;
    varying float vRingCoral;
    varying float vComet;
    varying float vAlpha;

    float hash21(vec2 p) {
      p = fract(p * vec2(234.34, 435.345));
      p += dot(p, p + 34.23);
      return fract(p.x * p.y);
    }

    void main() {
      vec2 uv = gl_PointCoord - 0.5;
      if (vAlpha < 0.015) discard;

      vec3 darkBase = mix(vec3(0.20, 0.21, 0.23), vec3(0.96, 0.97, 0.99), vLum);
      vec3 lightBase = mix(vec3(0.75, 0.76, 0.78), vec3(0.07, 0.08, 0.095), vLum);
      vec3 col = mix(darkBase, lightBase, uLightMode);

      vec3 brandTint = mix(uBrandAccent, uBrandAccent * 0.56, uLightMode);
      col = mix(col, brandTint, clamp(vAccent * 0.34, 0.0, 0.52));

      vec3 cometCol = mix(vec3(0.46, 0.85, 1.00), vec3(0.08, 0.42, 0.88), uLightMode);
      col = mix(col, cometCol, vComet);

      vec3 doneCol = mix(vec3(0.60, 0.95, 0.78), vec3(0.11, 0.53, 0.33), uLightMode);
      col = mix(col, doneCol, vDone * 0.58 * (1.0 - vComet));

      vec3 errCol = mix(vec3(0.95, 0.47, 0.47), vec3(0.79, 0.27, 0.27), uLightMode);
      float coralMix = max(vError * (0.55 + 0.42 * vLum) * (1.0 - vComet * 0.65), vRingCoral * 0.92);
      col = mix(col, errCol, coralMix);

      float offDim = mix(1.0, 0.52, uOffline);
      float grain = hash21(floor(gl_FragCoord.xy));

      if (uBloomPass > 0.5) {
        float r2 = dot(uv, uv);
        if (r2 > 0.25) discard;
        float halo = exp(-r2 * 12.5) * smoothstep(0.25, 0.025, r2);
        if (halo < 0.008) discard;

        // Subtle CRT/OLED sub-pixel RGB phosphor chromatic fringe in dark mode
        float hR = exp(-dot(uv - vec2(0.032, 0.0), uv - vec2(0.032, 0.0)) * 13.5);
        float hB = exp(-dot(uv + vec2(0.032, 0.0), uv + vec2(0.032, 0.0)) * 13.5);
        vec3 fringe = mix(
          vec3(mix(1.0, hR / max(halo, 0.001), 0.35), 1.0, mix(1.0, hB / max(halo, 0.001), 0.42)),
          vec3(1.0),
          uLightMode
        );

        float darkEnergy = (0.045 + 0.165 * vLum * vLum) + 0.28 * vComet + 0.14 * vAccent + 0.13 * vDone + 0.15 * coralMix;
        float lightColorEmit = max(vComet * 0.42, max(vRingCoral * 0.34, max(vDone * 0.22, max(vError * 0.20, vAccent * 0.18))));
        float bloomAmp = mix(darkEnergy, lightColorEmit, uLightMode);
        float grainMod = 0.82 + 0.36 * grain;

        gl_FragColor = vec4(col * clamp(fringe, 0.72, 1.32), clamp(halo * bloomAmp * vAlpha * offDim * grainMod, 0.0, 0.95));
        return;
      }

      vec2 q = abs(uv) - vec2(0.32);
      float d = length(max(q, 0.0)) + min(max(q.x, q.y), 0.0) - 0.08;
      float shape = 1.0 - smoothstep(-0.04, 0.06, d);
      if (shape < 0.02) discard;

      // Electronic micro-phosphor grain & incandescent core inside each crisp pixel die
      float pixelGrain = (grain - 0.5) * mix(0.18, 0.10, uLightMode);
      float scanMod = mix(0.94 + 0.06 * sin(gl_FragCoord.y * 3.14159), 1.0, uLightMode);
      float hotCore = exp(-dot(uv, uv) * 26.0) * (0.30 * vLum * vLum + 0.38 * vComet) * (1.0 - uLightMode);
      col = clamp(col * scanMod + pixelGrain + vec3(0.88, 0.94, 1.0) * hotCore, 0.0, 1.0);

      gl_FragColor = vec4(col, shape * vAlpha * offDim);
    }
  `;

  // =========================================================================
  // 4. SHARED AMBIENT MICRO-DUST FIELD
  // =========================================================================
  function buildAmbientDustScene(dpr) {
    const COUNT = 200;
    const pos = new Float32Array(COUNT * 3);
    const seed = new Float32Array(COUNT * 3);
    for (let i = 0; i < COUNT; i++) {
      pos[i * 3 + 0] = ((i * 0.6180339) % 1) * 2 - 1;
      pos[i * 3 + 1] = ((i * 0.3819660 + Math.sin(i) * 0.2) % 1) * 2 - 1;
      pos[i * 3 + 2] = 0;
      seed[i * 3 + 0] = (i * 0.7548776) % 1;
      seed[i * 3 + 1] = (i * 0.5698402) % 1;
      seed[i * 3 + 2] = 0.4 + 0.6 * ((i * 0.291) % 1);
    }
    const geom = new THREE.BufferGeometry();
    geom.setAttribute('position', new THREE.BufferAttribute(pos, 3));
    geom.setAttribute('aSeed', new THREE.BufferAttribute(seed, 3));
    const mat = new THREE.ShaderMaterial({
      transparent: true,
      depthWrite: false,
      uniforms: {
        uTime: { value: 0 },
        uDpr: { value: dpr },
        uLightMode: { value: 0 },
        uEnergy: { value: 0 },
      },
      vertexShader: /* glsl */ `
        attribute vec3 aSeed;
        uniform float uTime;
        uniform float uDpr;
        uniform float uEnergy;
        varying float vA;
        void main() {
          float driftX = fract((position.x * 0.5 + 0.5) + uTime * (0.004 + 0.006 * uEnergy) * aSeed.z) * 2.0 - 1.0;
          float driftY = position.y + sin(uTime * 0.35 + aSeed.x * 6.28) * 0.03;
          gl_Position = vec4(driftX, driftY, 0.0, 1.0);
          gl_PointSize = max(1.3, (1.4 + 1.1 * aSeed.y) * uDpr);
          vA = (0.05 + 0.07 * sin(uTime * 0.9 + aSeed.x * 12.0)) * (0.75 + 0.55 * uEnergy);
        }
      `,
      fragmentShader: /* glsl */ `
        precision mediump float;
        uniform float uLightMode;
        varying float vA;
        void main() {
          vec3 col = mix(vec3(0.92, 0.92, 0.94), vec3(0.12, 0.14, 0.16), uLightMode);
          gl_FragColor = vec4(col, vA);
        }
      `,
    });
    const scene = new THREE.Scene();
    scene.add(new THREE.Points(geom, mat));
    const camera = new THREE.OrthographicCamera(-1, 1, 1, -1, -1, 1);
    return { scene, camera, mat };
  }

  // =========================================================================
  // 4B. PROCEDURAL ELECTRONIC PHOSPHOR / ANTI-GLARE MICRO-GRAIN TILE
  // =========================================================================
  function initScreenGrain() {
    const el = document.getElementById('screenGrain');
    if (!el) return;
    const S = 160;
    const c = document.createElement('canvas');
    c.width = S;
    c.height = S;
    const ctx = c.getContext('2d');
    const img = ctx.createImageData(S, S);
    const data = img.data;
    let seed = 0x5f3759df;
    const nextRand = () => {
      seed = (seed * 1664525 + 1013904223) >>> 0;
      return seed / 4294967296;
    };
    for (let y = 0; y < S; y++) {
      const scanBias = (y & 1) ? 4 : -4;
      for (let x = 0; x < S; x++) {
        // Triangular-distribution electronic sensor/phosphor grain centered at 128
        const tri = (nextRand() + nextRand() - 1.0) * 44;
        const sparkle = nextRand() > 0.986 ? (nextRand() > 0.5 ? 26 : -24) : 0;
        const v = Math.max(0, Math.min(255, Math.round(128 + tri + scanBias + sparkle)));
        const idx = (y * S + x) * 4;
        data[idx] = v;
        data[idx + 1] = v;
        data[idx + 2] = Math.min(255, v + ((x % 3 === 2) ? 3 : 0));
        data[idx + 3] = 255;
      }
    }
    ctx.putImageData(img, 0, 0);
    el.style.backgroundImage = `url(${c.toDataURL('image/png')})`;
  }
  initScreenGrain();

  // =========================================================================
  // 5. THREE.JS RENDERER INIT (DUAL-PASS ADDITIVE BLOOM + GRANULAR PIXEL CORE)
  // =========================================================================
  const canvas = document.getElementById('webgl');
  const renderer = new THREE.WebGLRenderer({
    canvas,
    antialias: true,
    alpha: true,
    powerPreference: 'high-performance',
  });
  const dpr = Math.min(window.devicePixelRatio || 1, 1.8);
  renderer.setPixelRatio(dpr);
  renderer.setScissorTest(true);

  const dust = buildAmbientDustScene(dpr);
  const orbUnits = {};

  function applyBloomBlending(mat, isLight) {
    if (isLight) {
      mat.blending = THREE.NormalBlending;
    } else {
      mat.blending = THREE.CustomBlending;
      mat.blendEquation = THREE.AddEquation;
      mat.blendSrc = THREE.SrcAlphaFactor;
      mat.blendDst = THREE.OneFactor;
      mat.blendEquationAlpha = THREE.AddEquation;
      mat.blendSrcAlpha = THREE.OneFactor;
      mat.blendDstAlpha = THREE.OneMinusSrcAlphaFactor;
    }
    mat.needsUpdate = true;
  }

  AGENTS.forEach((cfg) => {
    const scene = new THREE.Scene();
    const camera = new THREE.PerspectiveCamera(36, 1, 0.1, 20);
    camera.position.set(0, 0, 4.45);

    const geom = buildUnifiedSculptureGeometry(cfg.id);
    const sharedUniforms = {
      uTime: { value: 0 },
      uDpr: { value: dpr },
      uScalePx: { value: 3.1 },
      uSignature: { value: cfg.signature },
      uDonePulse: { value: 0 },
      uLightMode: { value: 0 },
      uOffline: { value: 0 },
      uWeeklyPct: { value: -1 },
      uFivePct: { value: -1 },
      uWeeklyResetProg: { value: -1 },
      uFiveResetProg: { value: -1 },
      uBrandAccent: { value: new THREE.Vector3(...cfg.accent) },
      uW012: { value: new THREE.Vector3(1, 0, 0) },
      uW34: { value: new THREE.Vector2(0, 0) },
    };

    // Pass 0: Additive phosphor halation / soft glow under-pass
    const bloomMat = new THREE.ShaderMaterial({
      vertexShader: VERT_SHADER,
      fragmentShader: FRAG_SHADER,
      transparent: true,
      depthWrite: false,
      uniforms: { ...sharedUniforms, uBloomPass: { value: 1.0 } },
    });
    applyBloomBlending(bloomMat, false);
    const bloomPoints = new THREE.Points(geom, bloomMat);
    bloomPoints.renderOrder = 0;
    scene.add(bloomPoints);

    // Pass 1: Crisp depth-shaded granular micro-pixel die core
    const coreMat = new THREE.ShaderMaterial({
      vertexShader: VERT_SHADER,
      fragmentShader: FRAG_SHADER,
      transparent: true,
      depthWrite: false,
      blending: THREE.NormalBlending,
      uniforms: { ...sharedUniforms, uBloomPass: { value: 0.0 } },
    });
    const corePoints = new THREE.Points(geom, coreMat);
    corePoints.renderOrder = 1;
    scene.add(corePoints);

    orbUnits[cfg.id] = {
      scene,
      camera,
      mat: coreMat,
      bloomMat,
      sharedUniforms,
      lastBlendLight: false,
      anchor: document.getElementById(`anchor-${cfg.id}`),
      weights: [1, 0, 0, 0, 0],
      donePulse: 0,
    };
  });

  function resizeRenderer() {
    renderer.setSize(window.innerWidth, window.innerHeight, false);
    positionGlyphRail();
  }
  window.addEventListener('resize', resizeRenderer);
  window.addEventListener('orientationchange', () => setTimeout(resizeRenderer, 120));

  // =========================================================================
  // 6. ALGORITHMIC 44x5 DYNAMIC DOT-MATRIX SESSION RIBBON (MULTI-BLEND GLOW)
  // =========================================================================
  function drawPhosphorDot(ctx, x, y, sz, rgb, lum, isLight, glowStrength = 1.0) {
    const cx = x + sz * 0.5;
    const cy = y + sz * 0.5;

    if (!isLight) {
      if (lum > 0.16) {
        ctx.globalCompositeOperation = 'lighter';
        const outerSz = sz * 2.55;
        const outerA = Math.min(0.32, lum * lum * 0.15 * glowStrength);
        ctx.fillStyle = `rgba(${rgb[0]},${rgb[1]},${rgb[2]},${outerA.toFixed(3)})`;
        ctx.fillRect(cx - outerSz * 0.5, cy - outerSz * 0.5, outerSz, outerSz);

        const midSz = sz * 1.55;
        const midA = Math.min(0.45, lum * 0.28 * glowStrength);
        ctx.fillStyle = `rgba(${rgb[0]},${rgb[1]},${rgb[2]},${midA.toFixed(3)})`;
        ctx.fillRect(cx - midSz * 0.5, cy - midSz * 0.5, midSz, midSz);
        ctx.globalCompositeOperation = 'source-over';
      }

      ctx.fillStyle = `rgba(${rgb[0]},${rgb[1]},${rgb[2]},${lum.toFixed(3)})`;
      ctx.fillRect(x, y, sz, sz);

      if (lum > 0.48) {
        ctx.globalCompositeOperation = 'lighter';
        const hotSz = sz * 0.52;
        const hotA = Math.min(0.65, (lum - 0.35) * 0.72 * glowStrength);
        ctx.fillStyle = `rgba(255,255,255,${hotA.toFixed(3)})`;
        ctx.fillRect(cx - hotSz * 0.5, cy - hotSz * 0.5, hotSz, hotSz);
        ctx.globalCompositeOperation = 'source-over';
      }
    } else {
      const isColored = Math.abs(rgb[0] - rgb[2]) > 24 || Math.abs(rgb[1] - rgb[0]) > 24;
      if (isColored && lum > 0.30) {
        const bleedSz = sz * 1.95;
        const bleedA = Math.min(0.24, lum * 0.15 * glowStrength);
        ctx.fillStyle = `rgba(${rgb[0]},${rgb[1]},${rgb[2]},${bleedA.toFixed(3)})`;
        ctx.fillRect(cx - bleedSz * 0.5, cy - bleedSz * 0.5, bleedSz, bleedSz);
      }
      ctx.fillStyle = `rgba(${rgb[0]},${rgb[1]},${rgb[2]},${lum.toFixed(3)})`;
      ctx.fillRect(x, y, sz, sz);
    }
  }

  const matrixUnits = {};
  AGENTS.forEach(({ id }) => {
    const el = document.getElementById(`matrix-${id}`);
    el.width = Math.round(224 * dpr);
    el.height = Math.round(32 * dpr);
    matrixUnits[id] = { el, ctx: el.getContext('2d') };
  });

  function drawSessionMatrix(id, state, tSec, elapsedSecs, isLight, accentRgb) {
    const ctx = matrixUnits[id].ctx;
    const W = 224, H = 32;
    const innerW = 220, innerH = 26;
    const offX = (W - innerW) * 0.5;
    const offY = (H - innerH) * 0.5;
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    ctx.globalCompositeOperation = 'source-over';
    ctx.clearRect(0, 0, W, H);

    const COLS = 44, ROWS = 5;
    const stepX = innerW / COLS;
    const stepY = innerH / ROWS;
    const px = 2.6;

    const baseRgb = isLight ? [20, 22, 26] : [236, 236, 235];
    const coralRgb = isLight ? [201, 69, 69] : [230, 118, 118];
    const mintRgb = isLight ? [29, 135, 85] : [143, 224, 180];
    const blueRgb = isLight ? [51, 98, 184] : [150, 184, 242];

    const minuteCol = Math.floor((elapsedSecs / 60) % COLS);

    for (let c = 0; c < COLS; c++) {
      const u = c / (COLS - 1);
      for (let r = 0; r < ROWS; r++) {
        const v = (r - 2) / 2;
        let lum = 0.06;
        let col = baseRgb;

        if (state === 'idle') {
          const travel = (tSec * 0.14 + (id === 'codex' ? 0.5 : 0)) % 1;
          const ping = Math.exp(-Math.pow((u - travel) * 18, 2));
          lum = r === 2 ? (0.12 + 0.34 * ping) : 0.03;
        } else if (state === 'working') {
          const w1 = Math.sin(c * 0.45 - tSec * 4.4) * 0.55;
          const w2 = Math.cos(c * 0.92 + tSec * 2.9) * 0.35;
          const amp = Math.abs(w1 + w2) * 0.95;
          const distCenter = Math.abs(v);
          const lit = distCenter <= amp + 0.12 ? (1.0 - distCenter * 0.45) : 0.08;
          const playhead = Math.exp(-Math.pow((c - minuteCol) * 0.55, 2));
          lum = Math.min(1, lit * (0.28 + 0.55 * (0.5 + 0.5 * Math.sin(c * 0.3 - tSec * 3.5))) + playhead * 0.42);
          if (playhead > 0.5) col = accentRgb;
        } else if (state === 'thinking') {
          const p1 = 0.5 + 0.42 * Math.sin(tSec * 1.45);
          const p2 = 0.5 + 0.42 * Math.cos(tSec * 1.05);
          const g1 = Math.exp(-Math.pow((u - p1) * 7.5, 2));
          const g2 = Math.exp(-Math.pow((u - p2) * 9.0, 2));
          const envelope = Math.exp(-Math.pow(v * 1.4, 2));
          lum = 0.06 + (g1 * 0.72 + g2 * 0.48) * envelope;
          if (g1 + g2 > 0.6) col = blueRgb;
        } else if (state === 'done') {
          const dist = Math.abs(u - 0.5);
          const glow = Math.exp(-Math.pow(dist * 3.2, 2)) * (r === 2 ? 0.88 : 0.25);
          lum = Math.max(0.06, glow);
          col = mintRgb;
        } else if (state === 'error') {
          const qt = Math.floor(tSec * 12);
          const h = Math.abs(Math.sin(c * 17.3 + r * 31.7 + qt * 7.1) * 43758.5453) % 1;
          lum = h > 0.66 ? (0.35 + 0.55 * h) : 0.06;
          col = coralRgb;
        }

        drawPhosphorDot(
          ctx,
          offX + c * stepX + (stepX - px) * 0.5,
          offY + r * stepY + (stepY - px) * 0.5,
          px,
          col,
          lum,
          isLight,
          1.05
        );
      }
    }
  }

  // =========================================================================
  // 6B. ALGORITHMIC 4x5 DOT-MATRIX ELAPSED TIMER (TABULAR PIXEL FONT)
  // =========================================================================
  const DOT_FONT_4X5 = {
    '0': ['.##.', '#..#', '#..#', '#..#', '.##.'],
    '1': ['..#.', '.##.', '..#.', '..#.', '.###'],
    '2': ['.##.', '#..#', '..#.', '.#..', '####'],
    '3': ['###.', '...#', '.##.', '...#', '###.'],
    '4': ['#..#', '#..#', '####', '...#', '...#'],
    '5': ['####', '#...', '###.', '...#', '###.'],
    '6': ['.##.', '#...', '###.', '#..#', '.##.'],
    '7': ['####', '...#', '..#.', '.#..', '.#..'],
    '8': ['.##.', '#..#', '.##.', '#..#', '.##.'],
    '9': ['.##.', '#..#', '.###', '...#', '.##.'],
    ':': ['.', '#', '.', '#', '.'],
    'h': ['#...', '#...', '###.', '#..#', '#..#'],
    'm': ['.....', '##.##', '#.#.#', '#...#', '#...#'],
    'd': ['...#', '...#', '.###', '#..#', '.###'],
  };

  const elapsedUnits = {};
  AGENTS.forEach(({ id }) => {
    const el = document.getElementById(`elapsed-${id}`);
    elapsedUnits[id] = { el, ctx: el.getContext('2d'), lastW: 0 };
  });

  function drawElapsedMatrix(id, text, state, tSec, isLight) {
    const unit = elapsedUnits[id];
    const el = unit.el;
    const str = String(text || '').toLowerCase();

    if (!str) {
      el.classList.add('hidden');
      return;
    }
    el.classList.remove('hidden');

    const STEP = 2.5;
    const DOT = 1.68;
    const H = 17;
    const padY = (H - (4 * STEP + DOT)) * 0.5;

    let totalCols = 0;
    const glyphs = [];
    for (let i = 0; i < str.length; i++) {
      const g = DOT_FONT_4X5[str[i]];
      if (!g) continue;
      if (glyphs.length > 0) totalCols += 1;
      glyphs.push({ ch: str[i], rows: g, w: g[0].length });
      totalCols += g[0].length;
    }
    if (!glyphs.length) {
      el.classList.add('hidden');
      return;
    }

    const padX = 3;
    const cssW = Math.ceil((totalCols - 1) * STEP + DOT + padX * 2);
    if (unit.lastW !== cssW) {
      unit.lastW = cssW;
      el.style.width = `${cssW}px`;
      el.width = Math.round(cssW * dpr);
      el.height = Math.round(H * dpr);
    }

    const ctx = unit.ctx;
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    ctx.globalCompositeOperation = 'source-over';
    ctx.clearRect(0, 0, cssW, H);

    const fgRgb = isLight ? [20, 22, 26] : [236, 236, 235];
    const coralRgb = isLight ? [201, 69, 69] : [230, 118, 118];
    const mintRgb = isLight ? [29, 135, 85] : [143, 224, 180];
    const blueRgb = isLight ? [51, 98, 184] : [150, 184, 242];

    let rgb = fgRgb;
    let litAlpha = 0.88;
    if (state === 'thinking') {
      rgb = blueRgb;
      litAlpha = 0.94;
    } else if (state === 'done') {
      rgb = mintRgb;
      litAlpha = 0.92;
    } else if (state === 'error') {
      rgb = coralRgb;
      litAlpha = 0.92;
    }

    const colonPulse =
      state === 'working' || state === 'thinking'
        ? 0.38 + 0.62 * (0.5 + 0.5 * Math.sin(tSec * Math.PI * 2.0))
        : 1.0;

    let colCursor = 0;
    for (let gi = 0; gi < glyphs.length; gi++) {
      const { ch, rows, w } = glyphs[gi];
      for (let r = 0; r < 5; r++) {
        for (let c = 0; c < w; c++) {
          const on = rows[r][c] === '#';
          if (!on && ch === ':') continue;
          const a = on ? litAlpha * (ch === ':' ? colonPulse : 1.0) : 0.065;
          drawPhosphorDot(
            ctx,
            padX + (colCursor + c) * STEP,
            padY + r * STEP,
            DOT,
            rgb,
            a,
            isLight,
            on ? 0.95 : 0
          );
        }
      }
      colCursor += w + 1;
    }
  }

  // =========================================================================
  // 7. ANIMATED 5x5 PROCEDURAL PIXEL GLYPHS (5 STRICTLY REAL STATES)
  // =========================================================================
  const glyphCanvases = [];
  document.querySelectorAll('#glyphDock .glyph-btn').forEach((btn) => {
    const c = btn.querySelector('canvas');
    c.width = Math.round(24 * dpr);
    c.height = Math.round(24 * dpr);
    glyphCanvases.push({ st: btn.dataset.st, btn, ctx: c.getContext('2d') });
  });

  function drawStateGlyphs(tSec, isLight) {
    const fg = isLight ? [20, 22, 26] : [236, 236, 235];
    const coral = isLight ? [201, 69, 69] : [230, 118, 118];
    const mint = isLight ? [29, 135, 85] : [143, 224, 180];
    const blue = isLight ? [51, 98, 184] : [150, 184, 242];

    glyphCanvases.forEach(({ st, btn, ctx }) => {
      const active = btn.classList.contains('active');
      ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
      ctx.globalCompositeOperation = 'source-over';
      ctx.clearRect(0, 0, 24, 24);
      const cell = 4, sz = 2.6, pad = 2;

      let rgb = fg;
      if (active) {
        if (st === 'error') rgb = coral;
        else if (st === 'done') rgb = mint;
        else if (st === 'thinking') rgb = blue;
      }

      for (let y = 0; y < 5; y++) {
        for (let x = 0; x < 5; x++) {
          const dx = x - 2, dy = y - 2;
          const dist = Math.hypot(dx, dy);
          let v = 0;

          if (st === 'idle') {
            const inOuter = dist <= 2.15;
            const inCut = Math.hypot(dx - 0.9, dy + 0.4) < 1.55;
            v = inOuter && !inCut ? 0.9 : (inOuter ? 0.18 : 0);
          } else if (st === 'thinking') {
            const wy = 2 + Math.sin(x * 1.15 - (active ? tSec * 3.5 : 0)) * 1.3;
            v = Math.max(0, 1 - Math.abs(y - wy) * 0.72);
          } else if (st === 'working') {
            const phase = active ? (tSec * 2.4) % 2.6 : 1.0;
            const ring = Math.exp(-Math.pow(dist - phase, 2) * 2.2);
            v = Math.max(dist < 0.5 ? 0.95 : 0, ring * 0.92);
          } else if (st === 'done') {
            v = Math.abs(dist - 1.8) < 0.58 ? 0.95 : (dist < 0.5 ? 0.4 : 0);
          } else if (st === 'error') {
            const isX = Math.abs(dx) === Math.abs(dy);
            const flk = active ? (0.45 + 0.55 * Math.sin(tSec * 9.0 + x * 3 + y * 5)) : 0.85;
            v = isX ? flk : 0;
          }

          if (v > 0.08) {
            drawPhosphorDot(
              ctx,
              pad + x * cell + (cell - sz) * 0.5,
              pad + y * cell + (cell - sz) * 0.5,
              sz,
              rgb,
              v,
              isLight,
              active ? 1.15 : 0.25
            );
          }
        }
      }
    });
  }

  function positionGlyphRail() {
    const dock = document.getElementById('glyphDock');
    const rail = document.getElementById('glyphRail');
    const active = dock.querySelector('.glyph-btn.active');
    if (!active) return;
    const dockRect = dock.getBoundingClientRect();
    const btnRect = active.getBoundingClientRect();
    const center = btnRect.left - dockRect.left + btnRect.width * 0.5 - 6;
    rail.style.transform = `translateX(${center.toFixed(1)}px)`;

    const st = active.dataset.st;
    rail.style.background =
      st === 'error' ? 'var(--coral)'
      : st === 'done' ? 'var(--mint)'
      : st === 'thinking' ? 'var(--blue)'
      : 'var(--fg)';
  }

  // =========================================================================
  // 7B. WEB AUDIO SFX ENGINE (RED ALERT "BUILDING" + HARDWARE STATE CUES)
  // =========================================================================
  const SFX_SAMPLES = {
    working: '/sfx/working.wav',
    done: '/sfx/done.wav',
    error: '/sfx/error.wav',
  };

  const sfx = {
    enabled: (() => {
      try { return localStorage.getItem('vibebar_sfx') !== '0'; } catch (_) { return true; }
    })(),
    ctx: null,
    master: null,
    unlocked: false,
    rawBytes: {},
    fetchPromises: {},
    decoded: {},
    decodePromises: {},
    lastPlayMs: {},
    pulseUntilMs: 0,
  };

  function prefetchSfxSample(key) {
    const url = SFX_SAMPLES[key];
    if (!url) return Promise.resolve(null);
    if (sfx.rawBytes[key]) return Promise.resolve(sfx.rawBytes[key]);
    if (!sfx.fetchPromises[key]) {
      sfx.fetchPromises[key] = fetch(url)
        .then((r) => (r.ok ? r.arrayBuffer() : null))
        .then((buf) => {
          if (buf) sfx.rawBytes[key] = buf;
          return buf;
        })
        .catch(() => null);
    }
    return sfx.fetchPromises[key];
  }

  Object.keys(SFX_SAMPLES).forEach(prefetchSfxSample);

  function ensureAudioCtx() {
    if (sfx.ctx) return sfx.ctx;
    const Ctx = window.AudioContext || window.webkitAudioContext;
    if (!Ctx) return null;
    sfx.ctx = new Ctx();
    sfx.master = sfx.ctx.createGain();
    sfx.master.gain.value = sfx.enabled ? 1.0 : 0.0;
    sfx.master.connect(sfx.ctx.destination);
    return sfx.ctx;
  }

  function decodeBufferCompat(ctx, arrayBuf) {
    return new Promise((resolve) => {
      try {
        const copy = arrayBuf.slice(0);
        const maybePromise = ctx.decodeAudioData(
          copy,
          (decoded) => resolve(decoded),
          () => resolve(null)
        );
        if (maybePromise && typeof maybePromise.then === 'function') {
          maybePromise.then(resolve).catch(() => resolve(null));
        }
      } catch (_) {
        resolve(null);
      }
    });
  }

  function ensureSampleDecoded(key) {
    if (sfx.decoded[key]) return Promise.resolve(sfx.decoded[key]);
    const ctx = ensureAudioCtx();
    if (!ctx) return Promise.resolve(null);
    if (!sfx.decodePromises[key]) {
      sfx.decodePromises[key] = prefetchSfxSample(key).then((raw) => {
        if (!raw) return null;
        return decodeBufferCompat(ctx, raw).then((buf) => {
          if (buf) sfx.decoded[key] = buf;
          return buf;
        });
      });
    }
    return sfx.decodePromises[key];
  }

  function unlockAudio() {
    const ctx = ensureAudioCtx();
    if (!ctx) return false;
    if (ctx.state === 'suspended') {
      try { ctx.resume(); } catch (_) {}
    }
    if (!sfx.unlocked) {
      // Classic iOS/iPadOS Safari 1-sample silent unlock
      try {
        const silent = ctx.createBuffer(1, 1, 22050);
        const src = ctx.createBufferSource();
        src.buffer = silent;
        src.connect(ctx.destination);
        src.start(0);
      } catch (_) {}
      sfx.unlocked = true;
      Object.keys(SFX_SAMPLES).forEach(ensureSampleDecoded);
    }
    return true;
  }

  ['pointerdown', 'touchstart', 'keydown'].forEach((evName) => {
    window.addEventListener(
      evName,
      (ev) => {
        if (ev.target && ev.target.closest && ev.target.closest('#soundToggle')) return;
        unlockAudio();
      },
      { passive: true }
    );
  });

  function playTone(ctx, dest, { type = 'sine', f0, f1 = f0, start = 0, dur = 0.14, gain = 0.12 }) {
    const t0 = ctx.currentTime + start;
    const osc = ctx.createOscillator();
    const g = ctx.createGain();
    osc.type = type;
    osc.frequency.setValueAtTime(f0, t0);
    if (f1 !== f0) {
      osc.frequency.exponentialRampToValueAtTime(Math.max(40, f1), t0 + dur);
    }
    g.gain.setValueAtTime(0.0001, t0);
    g.gain.linearRampToValueAtTime(gain, t0 + 0.012);
    g.gain.exponentialRampToValueAtTime(0.0001, t0 + dur);
    osc.connect(g);
    g.connect(dest);
    osc.start(t0);
    osc.stop(t0 + dur + 0.02);
  }

  function playUnlockTick() {
    if (!sfx.enabled) return;
    const ctx = ensureAudioCtx();
    if (!ctx) return;
    if (ctx.state === 'suspended') ctx.resume().catch(() => {});
    playTone(ctx, sfx.master, { type: 'sine', f0: 760, f1: 980, dur: 0.055, gain: 0.06 });
    sfx.pulseUntilMs = performance.now() + 260;
  }

  function playStateSfx(state, opts = {}) {
    const { manual = false } = opts;
    if (!sfx.enabled || state === 'idle') return;
    if (manual) unlockAudio();
    if (!sfx.unlocked) return;

    const nowMs = Date.now();
    const minGap = manual ? 320 : (state === 'working' ? 4000 : 3500);
    if (nowMs - (sfx.lastPlayMs[state] || 0) < minGap) return;
    sfx.lastPlayMs[state] = nowMs;

    const ctx = ensureAudioCtx();
    if (!ctx) return;
    if (ctx.state === 'suspended') {
      ctx.resume().catch(() => {});
    }

    if (SFX_SAMPLES[state]) {
      ensureSampleDecoded(state).then((buf) => {
        if (!buf || !sfx.enabled) return;
        try {
          const src = ctx.createBufferSource();
          const gainNode = ctx.createGain();
          gainNode.gain.value = 0.88;
          src.buffer = buf;
          src.connect(gainNode);
          gainNode.connect(sfx.master);
          src.start(0);
          sfx.pulseUntilMs = performance.now() + Math.max(600, Math.round(buf.duration * 1000));
        } catch (_) {}
      });
      return;
    }

    if (state === 'done') {
      // Clean hardware VFD rising harmonic chime
      playTone(ctx, sfx.master, { type: 'triangle', f0: 587.33, dur: 0.22, gain: 0.11 });
      playTone(ctx, sfx.master, { type: 'sine', f0: 880.0, start: 0.085, dur: 0.30, gain: 0.12 });
      sfx.pulseUntilMs = performance.now() + 420;
    } else if (state === 'thinking') {
      // Ultra-subtle sonar relay pulse
      playTone(ctx, sfx.master, { type: 'sine', f0: 440, f1: 520, dur: 0.09, gain: 0.055 });
      sfx.pulseUntilMs = performance.now() + 260;
    } else if (state === 'error') {
      // Restrained low-power dual hardware alert
      playTone(ctx, sfx.master, { type: 'triangle', f0: 320, f1: 295, dur: 0.11, gain: 0.13 });
      playTone(ctx, sfx.master, { type: 'triangle', f0: 235, f1: 210, start: 0.13, dur: 0.15, gain: 0.13 });
      sfx.pulseUntilMs = performance.now() + 360;
    }
  }

  const soundToggleBtn = document.getElementById('soundToggle');
  const soundToggleCanvas = soundToggleBtn.querySelector('canvas');
  soundToggleCanvas.width = Math.round(24 * dpr);
  soundToggleCanvas.height = Math.round(24 * dpr);
  const soundToggleCtx = soundToggleCanvas.getContext('2d');

  const SPEAKER_ON_5X5 = [
    '..#..',
    '.##.#',
    '###..',
    '.##.#',
    '..#..',
  ];

  function drawSoundGlyph(tSec, isLight) {
    const ctx = soundToggleCtx;
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    ctx.globalCompositeOperation = 'source-over';
    ctx.clearRect(0, 0, 24, 24);

    const speaking = performance.now() < sfx.pulseUntilMs;
    soundToggleBtn.classList.toggle('muted', !sfx.enabled);
    soundToggleBtn.classList.toggle('speaking', speaking);

    const fg = isLight ? [20, 22, 26] : [236, 236, 235];
    const blue = isLight ? [51, 98, 184] : [150, 184, 242];
    const coral = isLight ? [201, 69, 69] : [230, 118, 118];

    const needsUnlock = sfx.enabled && !sfx.unlocked;
    const pulse = needsUnlock ? (0.45 + 0.50 * (0.5 + 0.5 * Math.sin(tSec * 2.8))) : 0.88;
    const cell = 4, sz = 2.5, pad = 2;

    for (let y = 0; y < 5; y++) {
      for (let x = 0; x < 5; x++) {
        let on = false;
        let rgb = fg;
        let v = 0;

        if (!sfx.enabled) {
          // Speaker cone (cols 0..2) + subtle X (cols 3..4)
          const cone = SPEAKER_ON_5X5[y][x] === '#' && x <= 2;
          const muteX = (x === 3 && (y === 1 || y === 3)) || (x === 4 && y === 2);
          if (cone) { on = true; v = 0.65; }
          else if (muteX) { on = true; rgb = coral; v = 0.72; }
        } else {
          const cone = SPEAKER_ON_5X5[y][x] === '#' && x <= 2;
          const wave = x === 4 && (y === 1 || y === 2 || y === 3);
          if (cone) {
            on = true;
            rgb = speaking ? blue : fg;
            v = speaking ? 0.96 : pulse;
          } else if (wave) {
            const wAmp = speaking
              ? 0.55 + 0.45 * Math.sin(tSec * 18.0 + y * 1.4)
              : (y === 2 ? 0.85 : 0.45) * pulse;
            on = true;
            rgb = speaking ? blue : (needsUnlock ? blue : fg);
            v = wAmp;
          }
        }

        if (on && v > 0.08) {
          drawPhosphorDot(
            ctx,
            pad + x * cell + (cell - sz) * 0.5,
            pad + y * cell + (cell - sz) * 0.5,
            sz,
            rgb,
            v,
            isLight,
            speaking ? 1.35 : (needsUnlock ? 0.85 : 0.45)
          );
        }
      }
    }
  }

  // =========================================================================
  // 8. OPTIMISTIC UI STATE & LIVE SSE TELEMETRY
  // =========================================================================
  const dom = {};
  AGENTS.forEach(({ id }) => {
    const root = document.getElementById(`entity-${id}`);
    dom[id] = {
      root,
      title: root.querySelector('.session-title'),
    };
  });

  const params = new URLSearchParams(window.location.search);
  const app = {
    demo: params.get('demo') === '1',
    autoCycle: params.get('auto') === '1',
    demoScene: params.get('state') || 'mixed',
    lightMode: params.get('theme') === 'light',
    lightSmooth: params.get('theme') === 'light' ? 1 : 0,
    offline: false,
    offlineSmooth: 0,
    liveHydrated: false,
    forceSyncVisuals: false,
    clockOffsetMs: 0,
    agents: {},
  };

  AGENTS.forEach(({ id }) => {
    const t = Date.now();
    app.agents[id] = {
      id,
      state: 'idle',
      title: '',
      startedAtMs: t,
      stateSinceMs: t,
      frozenDurMs: null,
      sessionWorkAnnounced: false,
      lastWorkSfxMs: 0,
      weeklyPct: null,
      weeklyCycle: null,
      fivePct: null,
      fiveReset: '',
      fiveCycle: null,
      dispWeekly: null,
      dispFive: null,
    };
  });

  if (app.lightMode) document.documentElement.classList.add('light');

  const DEMO_SCENES = {
    mixed: {
      antigravity: { state: 'working',  title: 'Agent监控软件部署方式选择', durSec: 1124, w: 74, wc: 0.49, f: 58, fr: '1h18m', fc: 0.74 },
      codex:       { state: 'thinking', title: '查找红警经典音效资源',     durSec: 142,  w: 92, wc: 0.08, f: 16, fr: '38m',   fc: 0.87 },
    },
    idle: {
      antigravity: { state: 'idle', title: 'Agent监控软件部署方式选择', durSec: 420, w: 74, wc: 0.49, f: 88, fr: '4h12m', fc: 0.16 },
      codex:       { state: 'idle', title: '查找红警经典音效资源',     durSec: 890, w: 92, wc: 0.08, f: 76, fr: '3h40m', fc: 0.27 },
    },
    thinking: {
      antigravity: { state: 'thinking', title: 'Agent监控软件部署方式选择', durSec: 142, w: 74, wc: 0.49, f: 62, fr: '2h10m', fc: 0.56 },
      codex:       { state: 'thinking', title: '查找红警经典音效资源',     durSec: 88,  w: 92, wc: 0.08, f: 71, fr: '1h55m', fc: 0.62 },
    },
    working: {
      antigravity: { state: 'working', title: 'Agent监控软件部署方式选择', durSec: 1124, w: 72, wc: 0.49, f: 52, fr: '1h18m', fc: 0.74 },
      codex:       { state: 'working', title: '查找红警经典音效资源',     durSec: 412,  w: 90, wc: 0.08, f: 64, fr: '1h42m', fc: 0.66 },
    },
    done: {
      antigravity: { state: 'done', title: 'Agent监控软件部署方式选择', durSec: 1180, w: 71, wc: 0.49, f: 50, fr: '1h15m', fc: 0.75 },
      codex:       { state: 'done', title: '查找红警经典音效资源',     durSec: 440,  w: 89, wc: 0.08, f: 62, fr: '1h40m', fc: 0.67 },
    },
    error: {
      antigravity: { state: 'error', title: 'Agent监控软件部署方式选择', durSec: 0, w: 12, wc: 0.02, f: 0, fr: '4h18m', fc: 0.14 },
      codex:       { state: 'error', title: '查找红警经典音效资源',     durSec: 0, w: 8,  wc: 0.83, f: 0, fr: '2h12m', fc: 0.56 },
    },
  };

  function applyDemoScene(sceneName, snapImmediate = false) {
    const preset = DEMO_SCENES[sceneName] || DEMO_SCENES.mixed;
    const now = Date.now();
    AGENTS.forEach(({ id }) => {
      const p = preset[id];
      const a = app.agents[id];
      a.state = p.state;
      a.title = p.title;
      a.startedAtMs = now - p.durSec * 1000;
      a.stateSinceMs = now - p.durSec * 1000;
      a.frozenDurMs = p.state === 'done' ? p.durSec * 1000 : null;
      a.weeklyPct = p.w;
      a.weeklyCycle = p.wc;
      a.fivePct = p.f;
      a.fiveReset = p.fr;
      a.fiveCycle = p.fc;
      if (a.dispWeekly === null || snapImmediate) a.dispWeekly = p.w;
      if (a.dispFive === null || snapImmediate) a.dispFive = p.f;
      if (p.state === 'done') orbUnits[id].donePulse = 0.01;
      if (snapImmediate) {
        const idx = Math.max(0, STATES.indexOf(p.state));
        orbUnits[id].weights = STATES.map((_, i) => (i === idx ? 1 : 0));
      }
    });
    updateDOM();
    app.forceSyncVisuals = true;
  }

  function compactReset(raw) {
    if (!raw) return '';
    return String(raw)
      .replace(/^Refreshes in\s+/i, '')
      .replace(/^Resets in\s+/i, '')
      .replace(/\s+/g, '')
      .trim();
  }

  function normalizeState(rawState, fivePct) {
    if (typeof fivePct === 'number' && fivePct <= 0.5 && rawState === 'idle') {
      return 'error';
    }
    return STATES.includes(rawState) ? rawState : 'idle';
  }

  function ingestServerPayload(payload) {
    if (!payload || !Array.isArray(payload.agents) || app.demo) return;
    setOffline(false);
    pulseSyncPixel();

    const isInitialSync = !app.liveHydrated;
    const nowMs = Date.now();
    if (typeof payload.server_time_ms === 'number' && payload.server_time_ms > 0) {
      app.clockOffsetMs = payload.server_time_ms - nowMs;
    }
    const serverNowMs = nowMs + app.clockOffsetMs;

    payload.agents.forEach((item) => {
      const a = app.agents[item.id];
      if (!a) return;

      const fiveVal = typeof item.quota?.five_hour_pct === 'number' ? item.quota.five_hour_pct : null;
      const weekVal = typeof item.quota?.weekly_pct === 'number' ? item.quota.weekly_pct : null;
      const nextSt = normalizeState(item.session?.state || 'idle', fiveVal);
      const nextTitle = item.session?.title || '';
      const prevSt = a.state;
      const titleChanged = !isInitialSync && nextTitle && a.title && nextTitle !== a.title;

      if (titleChanged || nextSt === 'idle' || nextSt === 'done' || nextSt === 'error') {
        a.sessionWorkAnnounced = false;
      }

      if ((prevSt === 'working' || prevSt === 'thinking') && nextSt === 'idle') {
        orbUnits[item.id].donePulse = 0.01;
      }

      if (!isInitialSync) {
        if (nextSt === 'working' && (prevSt !== 'working' || titleChanged)) {
          if (!a.sessionWorkAnnounced || nowMs - a.lastWorkSfxMs >= 20000) {
            playStateSfx('working');
            a.sessionWorkAnnounced = true;
            a.lastWorkSfxMs = nowMs;
          }
        } else if (nextSt === 'done' && prevSt !== 'done') {
          playStateSfx('done');
        } else if ((prevSt === 'working' || prevSt === 'thinking') && nextSt === 'idle') {
          playStateSfx('done');
        } else if (nextSt === 'error' && prevSt !== 'error') {
          playStateSfx('error');
        } else if (nextSt === 'thinking' && prevSt === 'idle') {
          playStateSfx('thinking');
        }
      } else if (nextSt === 'working') {
        a.sessionWorkAnnounced = true;
        a.lastWorkSfxMs = nowMs;
      }

      a.state = nextSt;
      a.title = nextTitle;
      a.startedAtMs = item.session?.started_at_ms || serverNowMs;
      a.stateSinceMs = item.session?.state_since_ms || a.startedAtMs;
      if (nextSt === 'done') {
        if (a.frozenDurMs === null) {
          a.frozenDurMs = Math.max(0, (a.stateSinceMs - a.startedAtMs) || (serverNowMs - a.startedAtMs));
        }
      } else {
        a.frozenDurMs = null;
      }

      if (weekVal !== null) {
        a.weeklyPct = weekVal;
        if (a.dispWeekly === null) a.dispWeekly = weekVal;
      }
      if (fiveVal !== null) {
        a.fivePct = fiveVal;
        if (a.dispFive === null) a.dispFive = fiveVal;
      }
      a.fiveReset = compactReset(item.quota?.five_hour_reset);
      a.weeklyCycle = typeof item.quota?.weekly_cycle_progress === 'number' ? item.quota.weekly_cycle_progress : null;
      a.fiveCycle = typeof item.quota?.five_hour_cycle_progress === 'number' ? item.quota.five_hour_cycle_progress : null;
    });
    app.liveHydrated = true;
    updateDOM();
    app.forceSyncVisuals = true;
  }

  function setOffline(flag) {
    app.offline = flag;
    document.documentElement.classList.toggle('offline', flag);
  }

  function pulseSyncPixel() {}

  let es = null;
  function connectSSE() {
    if (es) es.close();
    try {
      es = new EventSource('/api/events');
      es.addEventListener('studio', (ev) => {
        try { ingestServerPayload(JSON.parse(ev.data)); } catch (_) {}
      });
      es.onerror = () => { if (!app.demo) setOffline(true); };
    } catch (_) {
      if (!app.demo) setOffline(true);
    }
  }

  async function fetchInitial() {
    try {
      const r = await fetch('/api/studio', { cache: 'no-store' });
      if (r.ok) ingestServerPayload(await r.json());
    } catch (_) {
      if (!app.demo) setOffline(true);
    }
  }

  // =========================================================================
  // 9. DOM UPDATES & CONTROLS
  // =========================================================================
  function fmtDur(ms) {
    ms = Math.max(0, ms);
    const s = Math.floor(ms / 1000);
    const h = Math.floor(s / 3600);
    const m = Math.floor((s % 3600) / 60);
    const sec = s % 60;
    const pad = (n) => String(n).padStart(2, '0');
    return h > 0 ? `${h}:${pad(m)}:${pad(sec)}` : `${pad(m)}:${pad(sec)}`;
  }

  function softText(el, str) {
    if (el.dataset.v === str) return;
    const init = el.dataset.v === undefined;
    el.dataset.v = str;
    if (init) { el.textContent = str; return; }
    el.classList.add('fade');
    setTimeout(() => { el.textContent = str; el.classList.remove('fade'); }, 180);
  }

  function updateDOM() {
    let working = 0, thinking = 0, errored = 0;
    const stateSet = new Set();

    AGENTS.forEach(({ id }) => {
      const a = app.agents[id];
      const ui = dom[id];
      stateSet.add(a.state);
      if (a.state === 'working') working++;
      if (a.state === 'thinking') thinking++;
      if (a.state === 'error') errored++;

      STATES.forEach((st) => ui.root.classList.toggle(`state-${st}`, a.state === st));
      softText(ui.title, a.title || '');
    });

    const single = stateSet.size === 1 ? [...stateSet][0] : null;
    const activeGlyph = single || (working > 0 ? 'working' : thinking > 0 ? 'thinking' : errored > 0 ? 'error' : 'idle');
    let changed = false;
    document.querySelectorAll('#glyphDock .glyph-btn').forEach((btn) => {
      const should = btn.dataset.st === activeGlyph;
      if (btn.classList.contains('active') !== should) changed = true;
      btn.classList.toggle('active', should);
    });
    if (changed) positionGlyphRail();
  }

  const pill = document.getElementById('controlPill');
  const btnLive = document.getElementById('btnLive');
  const btnDemo = document.getElementById('btnDemo');
  const btnAuto = document.getElementById('btnAuto');
  const btnSound = document.getElementById('btnSound');

  function setSoundEnabled(next) {
    sfx.enabled = !!next;
    try { localStorage.setItem('vibebar_sfx', sfx.enabled ? '1' : '0'); } catch (_) {}
    if (sfx.master) sfx.master.gain.value = sfx.enabled ? 1.0 : 0.0;
    syncControlButtons();
  }

  function syncControlButtons() {
    btnLive.classList.toggle('active', !app.demo);
    btnDemo.classList.toggle('active', app.demo);
    btnAuto.classList.toggle('active', app.autoCycle);
    btnSound.classList.toggle('active', sfx.enabled);
    btnSound.textContent = sfx.enabled ? '音效: 开' : '音效: 关';
  }

  if (app.demo) {
    applyDemoScene(app.demoScene, true);
    if (params.get('controls') === '1') pill.classList.add('open');
  }
  syncControlButtons();

  // Long-press bottom glyph dock (0.6s) optionally reveals hidden preview controls
  let holdTimer = null;
  const dockEl = document.getElementById('footerAnchor');
  dockEl.addEventListener('pointerdown', (ev) => {
    if (ev.target.closest('#soundToggle')) return;
    holdTimer = setTimeout(() => pill.classList.toggle('open'), 600);
  });
  ['pointerup', 'pointerleave', 'pointercancel'].forEach((ev) => {
    dockEl.addEventListener(ev, () => clearTimeout(holdTimer));
  });

  let lastTap = 0;
  document.getElementById('stage').addEventListener('click', (ev) => {
    if (ev.target.closest('button')) return;
    const t = Date.now();
    if (t - lastTap < 330) {
      app.lightMode = !app.lightMode;
      document.documentElement.classList.toggle('light', app.lightMode);
      app.forceSyncVisuals = true;
    }
    lastTap = t;
  });

  AGENTS.forEach(({ id }) => {
    document.getElementById(`entity-${id}`).addEventListener('click', () => {
      if (!app.demo) return;
      const a = app.agents[id];
      const next = STATES[(STATES.indexOf(a.state) + 1) % STATES.length];
      a.state = next;
      a.stateSinceMs = Date.now();
      if (next === 'working' || next === 'thinking') {
        a.startedAtMs = Date.now();
        a.frozenDurMs = null;
      }
      if (next === 'done') {
        orbUnits[id].donePulse = 0.01;
        a.frozenDurMs = Math.max(0, Date.now() - a.startedAtMs);
      }
      if (next === 'error') a.fivePct = a.dispFive = 0;
      else if (a.fivePct === 0) a.fivePct = a.dispFive = 58;
      updateDOM();
      app.forceSyncVisuals = true;
      playStateSfx(next, { manual: true });
    });
  });

  document.querySelectorAll('#glyphDock .glyph-btn').forEach((btn) => {
    btn.addEventListener('click', (ev) => {
      ev.stopPropagation();
      const targetSt = btn.dataset.st;
      if (app.demo && btn.classList.contains('active') && !app.autoCycle) {
        app.demo = false;
        app.liveHydrated = false;
        syncControlButtons();
        fetchInitial();
        return;
      }
      app.demo = true;
      app.autoCycle = false;
      syncControlButtons();
      applyDemoScene(targetSt, false);
      playStateSfx(targetSt, { manual: true });
    });
  });

  soundToggleBtn.addEventListener('click', (ev) => {
    ev.stopPropagation();
    const wasLocked = !sfx.unlocked;
    unlockAudio();
    if (wasLocked && sfx.enabled) {
      playUnlockTick();
      return;
    }
    setSoundEnabled(!sfx.enabled);
    if (sfx.enabled) playUnlockTick();
  });

  btnSound.addEventListener('click', () => {
    unlockAudio();
    setSoundEnabled(!sfx.enabled);
    if (sfx.enabled) playUnlockTick();
  });

  btnLive.addEventListener('click', () => {
    app.demo = false;
    app.autoCycle = false;
    app.liveHydrated = false;
    syncControlButtons();
    fetchInitial();
  });

  btnDemo.addEventListener('click', () => {
    app.demo = true;
    app.autoCycle = false;
    syncControlButtons();
    setOffline(false);
    applyDemoScene('mixed', false);
    playStateSfx('working', { manual: true });
  });

  btnAuto.addEventListener('click', () => {
    app.autoCycle = !app.autoCycle;
    if (app.autoCycle) {
      app.demo = true;
      setOffline(false);
      applyDemoScene('idle', false);
    }
    syncControlButtons();
  });

  document.getElementById('btnTheme').addEventListener('click', () => {
    app.lightMode = !app.lightMode;
    document.documentElement.classList.toggle('light', app.lightMode);
    app.forceSyncVisuals = true;
  });

  document.getElementById('btnOffline').addEventListener('click', () => {
    setOffline(!app.offline);
  });

  let autoIdx = 0;
  setInterval(() => {
    if (!app.autoCycle) return;
    autoIdx = (autoIdx + 1) % STATES.length;
    const nextSt = STATES[autoIdx];
    applyDemoScene(nextSt, false);
    playStateSfx(nextSt, { manual: false });
  }, 4200);

  // =========================================================================
  // 10. 60FPS MASTER RENDER & OPTIMISTIC LOOP
  // =========================================================================
  let lastFrame = performance.now();
  let lastDomUpdate = 0;
  let lastMatrixUpdate = 0;

  function tick(now) {
    const dt = Math.min((now - lastFrame) / 1000, 0.05);
    lastFrame = now;
    const tSec = now * 0.001;

    app.lightSmooth += ((app.lightMode ? 1 : 0) - app.lightSmooth) * Math.min(1, dt * 4.0);
    app.offlineSmooth += ((app.offline ? 1 : 0) - app.offlineSmooth) * Math.min(1, dt * 3.5);

    const winW = window.innerWidth;
    const winH = window.innerHeight;

    renderer.setScissorTest(false);
    renderer.setViewport(0, 0, winW, winH);
    renderer.setClearColor(0x000000, 0);
    renderer.clear();

    const activeEnergy = AGENTS.reduce((acc, { id }) => {
      const st = app.agents[id].state;
      return acc + (st === 'working' || st === 'thinking' ? 0.5 : 0);
    }, 0);
    dust.mat.uniforms.uTime.value = tSec;
    dust.mat.uniforms.uLightMode.value = app.lightSmooth;
    dust.mat.uniforms.uEnergy.value = activeEnergy;
    renderer.render(dust.scene, dust.camera);

    renderer.setScissorTest(true);

    AGENTS.forEach((cfg) => {
      const id = cfg.id;
      const a = app.agents[id];
      const unit = orbUnits[id];
      const targetIdx = Math.max(0, STATES.indexOf(a.state));

      let sum = 0;
      for (let i = 0; i < 5; i++) {
        const target = i === targetIdx ? 1.0 : 0.0;
        unit.weights[i] += (target - unit.weights[i]) * Math.min(1, dt * 3.8);
        sum += unit.weights[i];
      }
      if (sum > 0.001) {
        for (let i = 0; i < 5; i++) unit.weights[i] /= sum;
      }

      if (unit.donePulse > 0) {
        unit.donePulse += dt * 0.85;
        if (unit.donePulse >= 1.0) unit.donePulse = 0;
      }

      if (a.dispFive !== null && a.fivePct !== null) {
        if (a.state === 'working' || a.state === 'thinking') {
          a.fivePct = Math.max(0, a.fivePct - dt * (app.demo ? 0.035 : 0.003));
        }
        a.dispFive += (a.fivePct - a.dispFive) * Math.min(1, dt * 2.5);
      }
      if (a.dispWeekly !== null && a.weeklyPct !== null) {
        if (a.state === 'working' || a.state === 'thinking') {
          a.weeklyPct = Math.max(0, a.weeklyPct - dt * (app.demo ? 0.005 : 0.0005));
        }
        a.dispWeekly += (a.weeklyPct - a.dispWeekly) * Math.min(1, dt * 2.5);
      }
      if (a.fiveCycle !== null) {
        a.fiveCycle = (a.fiveCycle + dt / (app.demo ? 90 : 18000)) % 1.0;
      }
      if (a.weeklyCycle !== null) {
        a.weeklyCycle = (a.weeklyCycle + dt / (app.demo ? 420 : 604800)) % 1.0;
      }

      const rect = unit.anchor.getBoundingClientRect();
      if (rect.width > 4 && rect.height > 4) {
        const x = Math.floor(rect.left);
        const y = Math.floor(winH - rect.bottom);
        const w = Math.ceil(rect.width);
        const h = Math.ceil(rect.height);

        unit.camera.aspect = w / h;
        unit.camera.updateProjectionMatrix();

        if (unit.lastBlendLight !== app.lightMode) {
          unit.lastBlendLight = app.lightMode;
          applyBloomBlending(unit.bloomMat, app.lightMode);
        }

        const scalePx = Math.max(2.3, Math.min(3.8, w / 98));
        const wPct = a.dispWeekly !== null ? a.dispWeekly / 100 : -1;
        const fPct = a.dispFive !== null ? a.dispFive / 100 : -1;
        const wProg = a.weeklyCycle !== null ? a.weeklyCycle : -1;
        const fProg = a.fiveCycle !== null ? a.fiveCycle : -1;

        [unit.mat.uniforms, unit.bloomMat.uniforms].forEach((u) => {
          u.uTime.value = tSec;
          u.uScalePx.value = scalePx;
          u.uDonePulse.value = unit.donePulse;
          u.uLightMode.value = app.lightSmooth;
          u.uOffline.value = app.offlineSmooth;
          u.uWeeklyPct.value = wPct;
          u.uFivePct.value = fPct;
          u.uWeeklyResetProg.value = wProg;
          u.uFiveResetProg.value = fProg;
          u.uW012.value.set(unit.weights[0], unit.weights[1], unit.weights[2]);
          u.uW34.value.set(unit.weights[3], unit.weights[4]);
        });

        renderer.setViewport(x, y, w, h);
        renderer.setScissor(x, y, w, h);
        renderer.render(unit.scene, unit.camera);
      }
    });

    if (app.forceSyncVisuals || now - lastMatrixUpdate >= 33) {
      app.forceSyncVisuals = false;
      lastMatrixUpdate = now;
      const wall = app.demo ? Date.now() : (Date.now() + app.clockOffsetMs);
      AGENTS.forEach((cfg) => {
        const a = app.agents[cfg.id];
        const elapsedSecs = Math.max(0, (wall - a.startedAtMs) / 1000);
        const rgb = cfg.accent.map((c) => Math.round(c * 255));
        drawSessionMatrix(cfg.id, a.state, tSec, elapsedSecs, app.lightMode, rgb);

        let elapsedText = '';
        if (a.state === 'working' || a.state === 'thinking') {
          elapsedText = fmtDur(wall - a.startedAtMs);
        } else if (a.state === 'done') {
          const doneMs = a.frozenDurMs !== null ? a.frozenDurMs : Math.max(0, wall - a.startedAtMs);
          elapsedText = fmtDur(doneMs);
        } else if (a.state === 'error' && a.fiveReset) {
          elapsedText = a.fiveReset;
        }
        drawElapsedMatrix(cfg.id, elapsedText, a.state, tSec, app.lightMode);
      });
      drawStateGlyphs(tSec, app.lightMode);
      drawSoundGlyph(tSec, app.lightMode);
    }

    if (now - lastDomUpdate >= 250) {
      lastDomUpdate = now;
      updateDOM(Date.now());
    }

    requestAnimationFrame(tick);
  }

  resizeRenderer();
  if (!app.demo) {
    fetchInitial();
    connectSSE();
  }
  updateDOM(Date.now());
  setTimeout(positionGlyphRail, 50);
  requestAnimationFrame(tick);
})();
