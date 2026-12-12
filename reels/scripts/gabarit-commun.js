/* Helpers communs aux carrousels Instagram, inclus dans chaque gabarit avant ses données.
   ajusterDiapos(N) : ajuste les titres, tronque à des mots entiers, puis renvoie les alertes de débordement
   (N diapos post, les suivantes sont des stories). */
const FAN=`<path d="M 50.0 107.8 A 50 50 0 0 1 52.3 95.0 L 77.1 102.8 A 24 24 0 0 0 76.0 109.0 Z" fill="#16233f"/><path d="M 37.2 84.0 A 68 68 0 0 1 46.1 68.6 L 81.0 95.4 A 24 24 0 0 0 77.8 100.8 Z" fill="#16233f"/><path d="M 36.6 51.9 A 86 86 0 0 1 53.8 37.5 L 87.1 89.8 A 24 24 0 0 0 82.3 93.8 Z" fill="#16233f"/><path d="M 53.8 21.3 A 100 100 0 0 1 78.4 12.4 L 94.8 86.6 A 24 24 0 0 0 88.9 88.7 Z" fill="#c9b78f"/><path d="M 86.9 10.9 A 100 100 0 0 1 113.1 10.9 L 103.1 86.2 A 24 24 0 0 0 96.9 86.2 Z" fill="#c9b78f"/><path d="M 121.6 12.4 A 100 100 0 0 1 146.2 21.3 L 111.1 88.7 A 24 24 0 0 0 105.2 86.6 Z" fill="#c9b78f"/><path d="M 146.2 37.5 A 86 86 0 0 1 163.4 51.9 L 117.7 93.8 A 24 24 0 0 0 112.9 89.8 Z" fill="#9e3038"/><path d="M 153.9 68.6 A 68 68 0 0 1 162.8 84.0 L 122.2 100.8 A 24 24 0 0 0 119.0 95.4 Z" fill="#9e3038"/><path d="M 147.7 95.0 A 50 50 0 0 1 150.0 107.8 L 124.0 109.0 A 24 24 0 0 0 122.9 102.8 Z" fill="#9e3038"/>`;
const LOGO=`<svg viewBox="0 0 200 116" aria-hidden="true">${FAN}</svg>`;
const C={for:"#14a37b",against:"#c8372c",abstention:"#d9931a",not_voting:"#8e98ad"};
const VIDE="#e1d6c0";
const esc=s=>String(s).replace(/&/g,'&amp;').replace(/</g,'&lt;').replace(/>/g,'&gt;');
const nb=n=>n.toLocaleString('fr-FR');
const pl=(n,s,p)=>`${nb(n)} ${n>1?p:s}`;

/* Titres longs : la taille baisse jusqu'à tenir dans la hauteur réservée. */
const ajusterDiapos=(N)=>{
  const trop=[];
  /* Texte limité à n lignes : on retire des mots entiers, puis « … ». */
  document.querySelectorAll('[data-lines]').forEach(e=>{
    const lim=+e.dataset.lines*parseFloat(getComputedStyle(e).lineHeight)+2;
    const mots=e.textContent.split(' ');
    while(e.scrollHeight>lim&&mots.length>1){mots.pop();e.textContent=mots.join(' ').replace(/[\s,;:·–.…-]+$/,'')+'…';}
  });
  document.querySelectorAll('[data-fit]').forEach(e=>{
    /* « dome » : la place qui reste entre le haut du titre et le dôme. */
    const lim=e.dataset.fit==='dome'
      ?e.closest('.sl').querySelector('.dome').getBoundingClientRect().top-e.getBoundingClientRect().top-30
      :+e.dataset.fit;
    let s=+e.dataset.max;e.style.fontSize=s+'px';
    /* Hauteur, et largeur : un mot plus large que la colonne fait baisser la taille au lieu d'être coupé. */
    const deborde=()=>e.scrollHeight>lim||e.scrollWidth>e.clientWidth+1;
    while(deborde()&&s>44){s-=2;e.style.fontSize=s+'px';}
    if(deborde())trop.push('trop long : '+e.textContent.slice(0,60));
  });
  /* Flèche « → » de la diapo 1 : retirée si une ligne de texte la toucherait. */
  document.querySelectorAll('.go').forEach(go=>{
    const g=go.getBoundingClientRect();
    const w=document.createTreeWalker(go.closest('.sl').querySelector('.in'),NodeFilter.SHOW_TEXT);
    for(let n;n=w.nextNode();){const rg=document.createRange();rg.selectNodeContents(n);
      if([...rg.getClientRects()].some(b=>b.right>g.left-24&&b.bottom>g.top-12&&b.top<g.bottom+12)){go.remove();break;}}
  });
  /* Contrôle : aucun mot ne dépasse de sa colonne. */
  document.querySelectorAll('.sl *').forEach(e=>{
    if(e.clientWidth&&e.scrollWidth>e.clientWidth+1&&!e.closest('svg'))trop.push('dépasse en largeur : '+e.textContent.slice(0,60));
  });
  /* Contrôle : rien ne doit déborder de sa diapo. */
  document.querySelectorAll('.sl').forEach((sl,i)=>{
    const q=s=>sl.querySelector(s)?.getBoundingClientRect();
    const top=q('.top'),dome=q('.dome'),inn=q('.in'),f=q('.ft');
    if(top&&dome&&top.bottom>dome.top-10)trop.push(`${i<N?'post':'story'} ${i%N+1} : le titre touche le dôme`);
    if(inn&&f&&inn.bottom>f.top-16)trop.push(`${i<N?'post':'story'} ${i%N+1} : le contenu touche la source`);
  });
  return trop;
};
