(function(){
  "use strict";
  var host=document.getElementById("pk-online-shell");
  var activeFrame=document.getElementById("pk-online-frame");
  if(!host||!activeFrame)return;
  var path=location.pathname;
  var deviceMatch=path.match(/\/(mobile|tablet|ios)\.html$/);
  if(!deviceMatch)return;
  var device=deviceMatch[1];
  var mode="3D",pendingFrame=null,pendingMode=null;
  try{
    mode=localStorage.getItem("pk_online_view_mode")==="2D"?"2D":"3D";
    if(!localStorage.getItem("pk_online_view_mode"))localStorage.setItem("pk_online_view_mode","3D");
  }catch(e){}
  function runtimePath(target){
    return path.replace(/\/(?:2D|3D)\/online\//,"/"+target+"/online/").replace(/\/(mobile|tablet|ios)\.html$/,"/"+device+"-runtime.html");
  }
  function versioned(url){var u=new URL(url,location.origin);u.searchParams.set("pk_runtime","8");return u.pathname+u.search+u.hash;}
  function makeFrame(id){
    var f=document.createElement("iframe");
    f.id=id;f.title="Poker KLOO Online";
    f.setAttribute("allow","fullscreen; orientation-lock; autoplay; clipboard-read; clipboard-write");
    f.setAttribute("allowfullscreen","");
    f.setAttribute("webkitallowfullscreen","");
    f.style.cssText="position:absolute;inset:0;display:block;width:100%;height:100%;border:0;margin:0;padding:0;background:#000;opacity:1;transition:opacity .14s ease;";
    return f;
  }
  activeFrame.src=versioned(runtimePath(mode)+location.search+location.hash);
  window.addEventListener("message",function(event){
    if(event.origin!==location.origin)return;
    var data=event.data;
    if(!data||typeof data!=="object")return;
    if(data.type==="pk-offline-switch-to-online"&&event.source===activeFrame.contentWindow){
      var online;
      try{online=new URL(data.nextPath,location.origin);}catch(e){return;}
      var expectedOnlinePath=path.replace(/\\/(?:2D|3D)\\/online\\/ios\\.html$/,"/2D/online/ios.html");
      if(online.origin!==location.origin||online.pathname!==expectedOnlinePath)return;
      mode="2D";
      try{localStorage.setItem("pk_online_view_mode","2D");}catch(e){}
      activeFrame.src=versioned(runtimePath("2D")+online.search+online.hash);
      return;
    }
    if(data.type==="pk-online-switch-to-offline"&&event.source===activeFrame.contentWindow){
      if(mode!=="2D")return;
      var offline;
      try{offline=new URL(data.nextPath,location.origin);}catch(e){return;}
      var expectedOfflinePath=path.replace(/\/(?:2D|3D)\/online\/ios\.html$/,"/2D/offline/ios.html");
      if(offline.origin!==location.origin||offline.pathname!==expectedOfflinePath)return;
      activeFrame.src=offline.pathname+offline.search+offline.hash;
      return;
    }
    if(data.type==="pk-online-mode-switch"&&event.source===activeFrame.contentWindow){
      if(!(data.targetMode==="2D"||data.targetMode==="3D")||data.targetMode===mode)return;
      var next;
      try{next=new URL(data.nextPath,location.origin);}catch(e){return;}
      if(next.origin!==location.origin||!/^\/(?:[^/]+\/)*(?:2D|3D)\/online\/(?:mobile|tablet|ios)(?:-runtime)?\.html$/.test(next.pathname))return;
      var targetRuntime=next.pathname.replace(/\/(mobile|tablet|ios)(?:-runtime)?\.html$/,"/"+device+"-runtime.html");
      if(pendingFrame){pendingFrame.remove();pendingFrame=null;pendingMode=null;}
      try{localStorage.setItem("pk_online_view_mode",data.targetMode);}catch(e){}
      pendingMode=data.targetMode;
      pendingFrame=makeFrame("pk-online-pending");
      pendingFrame.style.opacity="0";
      pendingFrame.style.pointerEvents="none";
      host.appendChild(pendingFrame);
      pendingFrame.src=versioned(targetRuntime+next.search+next.hash);
      return;
    }
    if(data.type==="pk-online-lobby-ready"&&pendingFrame&&event.source===pendingFrame.contentWindow){
      var old=activeFrame,ready=pendingFrame;
      activeFrame=ready;pendingFrame=null;mode=pendingMode||mode;pendingMode=null;
      ready.id="pk-online-frame";
      ready.style.pointerEvents="auto";
      requestAnimationFrame(function(){ready.style.opacity="1";old.style.opacity="0";});
      setTimeout(function(){if(old&&old.parentNode)old.remove();},180);
    }
  });
})();