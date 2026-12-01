const CATALOG=[
{id:"avatar2",title:"Avatar 2",year:2022,rating:"PG-13",runtime:"3h 12min",score:"7.6",genres:["Sci-Fi","Action"],img:"assets/avatar2.svg",desc:"Jake Sully and Neytiri protect their family on Pandora when an ancient threat resurfaces.",cast:"Sam Worthington, Zoe Saldana, Sigourney Weaver",director:"James Cameron"},
{id:"got",title:"Game of Thrones",year:2011,rating:"TV-MA",runtime:"8 Seasons",score:"9.2",genres:["Series","Fantasy","Drama"],img:"assets/game-of-thrones.svg",desc:"Nine noble families wage war for control of the Iron Throne of Westeros.",cast:"Emilia Clarke, Kit Harington, Peter Dinklage",director:"HBO Series"},
{id:"hotd",title:"House of the Dragon",year:2022,rating:"TV-MA",runtime:"2 Seasons",score:"8.4",genres:["Series","Fantasy","Drama"],img:"assets/house-of-the-dragon.svg",desc:"The Targaryen dynasty at the height of its power — and the beginning of its fall.",cast:"Matt Smith, Emma D'Arcy, Olivia Cooke",director:"HBO Series"},
{id:"scarface",title:"Scarface",year:1983,rating:"R",runtime:"2h 50min",score:"8.3",genres:["Crime","Drama"],img:"assets/scarface.svg",desc:"Tony Montana rises through Miami's criminal underworld with ruthless ambition.",cast:"Al Pacino, Michelle Pfeiffer",director:"Brian De Palma"},
{id:"goodfellas",title:"Goodfellas",year:1990,rating:"R",runtime:"2h 25min",score:"8.7",genres:["Crime","Drama"],img:"assets/goodfellas.svg",desc:"Henry Hill lives the mob life he always dreamed of — until it all unravels.",cast:"Ray Liotta, Robert De Niro, Joe Pesci",director:"Martin Scorsese"},
{id:"corpses",title:"House of 1000 Corpses",year:2003,rating:"R",runtime:"1h 29min",score:"6.0",genres:["Horror"],img:"assets/house-1000-corpses.svg",desc:"Two couples stranded near a remote house fall into the hands of a murderous family.",cast:"Sid Haig, Bill Moseley, Sheri Moon Zombie",director:"Rob Zombie"},
{id:"endgame",title:"Avengers: Endgame",year:2019,rating:"PG-13",runtime:"3h 1min",score:"8.4",genres:["Action","Sci-Fi"],img:"assets/avengers-endgame.svg",desc:"The Avengers assemble once more to undo Thanos' snap and restore the universe.",cast:"Robert Downey Jr., Chris Evans, Scarlett Johansson",director:"Anthony & Joe Russo"},
{id:"inception",title:"Inception",year:2010,rating:"PG-13",runtime:"2h 28min",score:"8.8",genres:["Sci-Fi","Action"],img:"assets/inception.svg",desc:"A thief who steals secrets from dreams is hired to plant an idea instead.",cast:"Leonardo DiCaprio, Joseph Gordon-Levitt, Elliot Page",director:"Christopher Nolan"},
{id:"darkknight",title:"The Dark Knight",year:2008,rating:"PG-13",runtime:"2h 32min",score:"9.0",genres:["Action","Crime"],img:"assets/dark-knight.svg",desc:"Batman faces the Joker, a criminal mastermind who plunges Gotham into chaos.",cast:"Christian Bale, Heath Ledger, Aaron Eckhart",director:"Christopher Nolan"},
{id:"lotr",title:"The Lord of the Rings",year:2001,rating:"PG-13",runtime:"2h 58min",score:"8.9",genres:["Fantasy","Action"],img:"assets/lotr.svg",desc:"A hobbit and his companions set out to destroy the One Ring and defeat Sauron.",cast:"Elijah Wood, Ian McKellen, Viggo Mortensen",director:"Peter Jackson"},
{id:"dune",title:"Dune: Part Two",year:2024,rating:"PG-13",runtime:"2h 46min",score:"8.2",genres:["Sci-Fi","Action"],img:"assets/dune.svg",desc:"Paul Atreides unites with the Fremen and wages war against House Harkonnen.",cast:"Timothee Chalamet, Zendaya",director:"Denis Villeneuve"},
{id:"wick",title:"John Wick 4",year:2023,rating:"R",runtime:"2h 49min",score:"7.6",genres:["Action","Crime"],img:"assets/john-wick-4.svg",desc:"John Wick uncovers a path to defeating the High Table — at a price.",cast:"Keanu Reeves, Donnie Yen",director:"Chad Stahelski"},
{id:"oppenheimer",title:"Oppenheimer",year:2023,rating:"R",runtime:"3h 0min",score:"8.1",genres:["Drama"],img:"assets/oppenheimer.svg",desc:"The story of J. Robert Oppenheimer and the creation of the atomic bomb.",cast:"Cillian Murphy, Emily Blunt, Matt Damon",director:"Christopher Nolan"},
{id:"topgun",title:"Top Gun: Maverick",year:2022,rating:"PG-13",runtime:"2h 10min",score:"8.2",genres:["Action","Drama"],img:"assets/top-gun.svg",desc:"Maverick trains a new squad of graduates for a mission no pilot has survived.",cast:"Tom Cruise, Miles Teller, Jennifer Connelly",director:"Joseph Kosinski"},
{id:"godfather",title:"The Godfather",year:1972,rating:"R",runtime:"2h 55min",score:"9.2",genres:["Crime","Drama"],img:"assets/godfather.svg",desc:"The aging head of a crime family transfers control to his reluctant youngest son.",cast:"Marlon Brando, Al Pacino, James Caan",director:"Francis Ford Coppola"},
{id:"pulp",title:"Pulp Fiction",year:1994,rating:"R",runtime:"2h 34min",score:"8.9",genres:["Crime","Drama"],img:"assets/pulp-fiction.svg",desc:"The lives of two hitmen, a boxer and a gangster's wife intertwine in Los Angeles.",cast:"John Travolta, Samuel L. Jackson, Uma Thurman",director:"Quentin Tarantino"},
{id:"shawshank",title:"The Shawshank Redemption",year:1994,rating:"R",runtime:"2h 22min",score:"9.3",genres:["Drama"],img:"assets/shawshank.svg",desc:"A banker sentenced to life at Shawshank prison forms an unlikely friendship and hope endures.",cast:"Tim Robbins, Morgan Freeman",director:"Frank Darabont"},
{id:"interstellar",title:"Interstellar",year:2014,rating:"PG-13",runtime:"2h 49min",score:"8.7",genres:["Sci-Fi","Drama"],img:"assets/interstellar.svg",desc:"Explorers travel through a wormhole in search of a new home for humanity.",cast:"Matthew McConaughey, Anne Hathaway",director:"Christopher Nolan"}
];
const ROWS=[
{title:"Bam's Picks",ids:["got","hotd","scarface","goodfellas","corpses"]},
{title:"Trending Now",ids:["dune","wick","oppenheimer","topgun","avatar2"]},
{title:"Latest Distributions",idAttr:"distributions",ids:["endgame","inception","darkknight","lotr"]},
{title:"Bamwood Classics",ids:["godfather","pulp","shawshank","interstellar","scarface"]}
];
let genre="All",query="";
const rowsEl=document.getElementById("rows");
function render(){
 rowsEl.innerHTML="";let any=false;
 ROWS.forEach(r=>{
  const items=r.ids.map(id=>CATALOG.find(c=>c.id===id)).filter(c=>c&&(genre==="All"||c.genres.includes(genre))&&c.title.toLowerCase().includes(query));
  if(!items.length)return;any=true;
  const sec=document.createElement("section");sec.className="row";if(r.idAttr)sec.id=r.idAttr;
  sec.innerHTML=`<h3>${r.title}</h3><div class="grid">${items.map(c=>`<article class="card glass" data-open="${c.id}" tabindex="0"><img src="${c.img}" alt="${c.title} poster"><h4>${c.title}</h4><p>${c.year} &bull; ${c.genres.join(" / ")}</p></article>`).join("")}</div>`;
  rowsEl.appendChild(sec);
 });
 document.getElementById("noResults").hidden=any;
 document.querySelectorAll("[data-open]").forEach(el=>el.addEventListener("click",()=>openDetail(el.dataset.open)));
}
function openDetail(id){
 const c=CATALOG.find(x=>x.id===id);if(!c)return;
 document.getElementById("modalImg").src=c.img;
 document.getElementById("modalTitle").textContent=c.title;
 document.getElementById("modalMeta").innerHTML=`<span>${c.rating}</span><span>${c.runtime}</span><span>IMDb ${c.score}</span><span>${c.year}</span>`;
 document.getElementById("modalDesc").textContent=c.desc;
 document.getElementById("modalCast").textContent="Cast: "+c.cast+" · Director: "+c.director;
 document.getElementById("modal").hidden=false;
}
document.getElementById("closeModal").onclick=()=>document.getElementById("modal").hidden=true;
document.getElementById("modal").addEventListener("click",e=>{if(e.target.id==="modal")e.target.hidden=true});
document.querySelector("[data-open='avatar2']").addEventListener("click",()=>openDetail("avatar2"));
document.getElementById("searchInput").addEventListener("input",e=>{query=e.target.value.trim().toLowerCase();render()});
document.querySelectorAll(".chip").forEach(ch=>ch.addEventListener("click",()=>{document.querySelectorAll(".chip").forEach(x=>x.classList.remove("active"));ch.classList.add("active");genre=ch.dataset.genre;render()}));
render();
// Raindrops on a window
const cv=document.getElementById("rain"),ctx=cv.getContext("2d");let drops=[];
function size(){cv.width=innerWidth;cv.height=innerHeight;drops=Array.from({length:90},()=>({x:Math.random()*cv.width,y:Math.random()*cv.height,r:Math.random()*2.2+.6,s:Math.random()*.7+.15}))}
size();addEventListener("resize",size);
(function loop(){ctx.clearRect(0,0,cv.width,cv.height);ctx.fillStyle="rgba(200,230,255,.75)";drops.forEach(d=>{ctx.beginPath();ctx.arc(d.x,d.y,d.r,0,7);ctx.fill();d.y+=d.s;if(d.y>cv.height){d.y=-5;d.x=Math.random()*cv.width}});requestAnimationFrame(loop)})();
