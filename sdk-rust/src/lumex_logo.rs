/// Lumex SDK logo — full 200×200 version for splash screens, docs, and app icons.
pub const LUMEX_LOGO_SVG: &str = r###"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 200 200" width="200" height="200">
  <defs>
    <linearGradient id="hexGrad" x1="0%" y1="0%" x2="100%" y2="100%">
      <stop offset="0%"   stop-color="#0F172A"/>
      <stop offset="100%" stop-color="#164E63"/>
    </linearGradient>
    <linearGradient id="faceTop" x1="0%" y1="0%" x2="0%" y2="100%">
      <stop offset="0%"   stop-color="#67E8F9"/>
      <stop offset="100%" stop-color="#06B6D4"/>
    </linearGradient>
    <linearGradient id="faceMid" x1="0%" y1="0%" x2="100%" y2="0%">
      <stop offset="0%"   stop-color="#06B6D4"/>
      <stop offset="100%" stop-color="#0E7490"/>
    </linearGradient>
    <linearGradient id="faceBot" x1="0%" y1="0%" x2="100%" y2="100%">
      <stop offset="0%"   stop-color="#0E7490"/>
      <stop offset="100%" stop-color="#083344"/>
    </linearGradient>
    <linearGradient id="beamGrad" x1="0%" y1="0%" x2="100%" y2="0%">
      <stop offset="0%"   stop-color="#A5F3FC" stop-opacity="0.9"/>
      <stop offset="100%" stop-color="#06B6D4" stop-opacity="0"/>
    </linearGradient>
    <linearGradient id="beamGrad2" x1="100%" y1="0%" x2="0%" y2="0%">
      <stop offset="0%"   stop-color="#A5F3FC" stop-opacity="0.9"/>
      <stop offset="100%" stop-color="#06B6D4" stop-opacity="0"/>
    </linearGradient>
    <filter id="glow" x="-20%" y="-20%" width="140%" height="140%">
      <feGaussianBlur in="SourceGraphic" stdDeviation="3" result="blur"/>
      <feMerge><feMergeNode in="blur"/><feMergeNode in="SourceGraphic"/></feMerge>
    </filter>
    <filter id="outerGlow" x="-30%" y="-30%" width="160%" height="160%">
      <feGaussianBlur in="SourceGraphic" stdDeviation="6" result="blur"/>
      <feMerge><feMergeNode in="blur"/><feMergeNode in="SourceGraphic"/></feMerge>
    </filter>
    <clipPath id="hexClip">
      <polygon points="100,10 182,55 182,145 100,190 18,145 18,55"/>
    </clipPath>
  </defs>

  <polygon points="100,10 182,55 182,145 100,190 18,145 18,55"
           fill="#06B6D4" opacity="0.12" filter="url(#outerGlow)"/>
  <polygon points="100,10 182,55 182,145 100,190 18,145 18,55"
           fill="url(#hexGrad)"/>
  <polygon points="100,10 182,55 182,145 100,190 18,145 18,55"
           fill="none" stroke="#06B6D4" stroke-width="2" opacity="0.6"/>

  <g clip-path="url(#hexClip)" opacity="0.25">
    <polygon points="100,100 108,95 170,30 164,38"   fill="url(#beamGrad)"/>
    <polygon points="100,100 105,108 182,110 182,100" fill="url(#beamGrad)"/>
    <polygon points="100,100 108,105 165,170 158,175" fill="url(#beamGrad)"/>
    <polygon points="100,100 92,95 36,30 42,38"      fill="url(#beamGrad2)"/>
    <polygon points="100,100 95,108 18,110 18,100"   fill="url(#beamGrad2)"/>
    <polygon points="100,100 92,105 42,170 36,175"   fill="url(#beamGrad2)"/>
  </g>

  <polygon points="100,52 130,88 100,80 70,88"
           fill="url(#faceTop)" filter="url(#glow)"/>
  <polygon points="100,80 70,88 70,128 100,148"  fill="url(#faceMid)"/>
  <polygon points="100,80 130,88 130,128 100,148" fill="url(#faceBot)"/>
  <polygon points="100,52 130,88 130,128 100,148 70,128 70,88"
           fill="none" stroke="#A5F3FC" stroke-width="1.2" opacity="0.7"/>
  <line x1="100" y1="52" x2="130" y2="88" stroke="#E0F9FF" stroke-width="1" opacity="0.5"/>
  <line x1="100" y1="52" x2="70"  y2="88" stroke="#E0F9FF" stroke-width="1" opacity="0.5"/>

  <text x="78"  y="128" font-family="'Segoe UI',system-ui,sans-serif"
        font-size="36" font-weight="700" fill="#E0F9FF" opacity="0.9"
        filter="url(#glow)">L</text>
  <text x="108" y="128" font-family="'Segoe UI',system-ui,sans-serif"
        font-size="28" font-weight="400" fill="#06B6D4" opacity="0.85"
        filter="url(#glow)">x</text>
  <text x="100" y="175" font-family="'Segoe UI',system-ui,sans-serif"
        font-size="13" font-weight="600" letter-spacing="3"
        fill="#67E8F9" opacity="0.75" text-anchor="middle">LUMEX</text>
</svg>"###;

/// Lumex SDK icon — compact 32×32 version for favicons and toolbar icons.
pub const LUMEX_LOGO_ICON_SVG: &str = r###"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 32 32" width="32" height="32">
  <defs>
    <linearGradient id="bg" x1="0%" y1="0%" x2="100%" y2="100%">
      <stop offset="0%"   stop-color="#0F172A"/>
      <stop offset="100%" stop-color="#164E63"/>
    </linearGradient>
    <linearGradient id="t" x1="0%" y1="0%" x2="0%" y2="100%">
      <stop offset="0%"   stop-color="#A5F3FC"/>
      <stop offset="100%" stop-color="#06B6D4"/>
    </linearGradient>
    <linearGradient id="l" x1="0%" y1="0%" x2="100%" y2="0%">
      <stop offset="0%"   stop-color="#06B6D4"/>
      <stop offset="100%" stop-color="#0E7490"/>
    </linearGradient>
    <linearGradient id="r" x1="0%" y1="0%" x2="100%" y2="100%">
      <stop offset="0%"   stop-color="#0E7490"/>
      <stop offset="100%" stop-color="#083344"/>
    </linearGradient>
  </defs>
  <polygon points="16,1.5 29,8.5 29,23.5 16,30.5 3,23.5 3,8.5"
           fill="url(#bg)" stroke="#06B6D4" stroke-width="0.6" opacity="0.9"/>
  <polygon points="16,7 21,13 16,12 11,13"  fill="url(#t)"/>
  <polygon points="16,12 11,13 11,20 16,24" fill="url(#l)"/>
  <polygon points="16,12 21,13 21,20 16,24" fill="url(#r)"/>
  <polygon points="16,7 21,13 21,20 16,24 11,20 11,13"
           fill="none" stroke="#A5F3FC" stroke-width="0.5" opacity="0.8"/>
  <text x="9"  y="23" font-family="system-ui,sans-serif" font-size="8"
        font-weight="700" fill="#E0F9FF">L</text>
  <text x="17" y="23" font-family="system-ui,sans-serif" font-size="6.5"
        font-weight="400" fill="#06B6D4">x</text>
</svg>"###;
