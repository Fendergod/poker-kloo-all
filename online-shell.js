(function(){
  "use strict";
  var frame=document.getElementById("pk-online-frame");
  if(!frame)return;
  var path=location.pathname;
  var deviceMatch=path.match(/\/(mobile|tablet|ios)(?:-runtime)?\.html$/);
  if(!deviceMatch)return;
  var device=deviceMatch[1];
  var mode="3D";
  try{
    mode=localStorage.getItem("pk_online_view_mode")==="2D"?"2D":"3D";
    if(!localStorage.getItem("pk_online_view_mode"))localStorage.setItem("pk_online_view_mode","3D");
  }catch(e){}
  function runtimePath(target){
    return path.replace(/\/(?:2D|3D)\/online\//,"/"+target+"/online/").replace(/\/(mobile|tablet|ios)(?:-runtime)?\.html$/,"/"+device+"-runtime.html");
  }
  frame.src=runtimePath(mode)+location.search+location.hash;
  window.addEventListener("message",function(event){
    if(event.origin!==location.origin||event.source!==frame.contentWindow)return;
    var data=event.data;
    if(!data||data.type!=="pk-online-mode-switch"||!(data.targetMode==="2D"||data.targetMode==="3D"))return;
    var next;
    try{next=new URL(data.nextPath,location.origin);}catch(e){return;}
    if(next.origin!==location.origin||!/^\/(?:[^/]+\/)*(?:2D|3D)\/online\/(?:mobile|tablet|ios)(?:-runtime)?\.html$/.test(next.pathname))return;
    var targetRuntime=next.pathname.replace(/\/(mobile|tablet|ios)(?:-runtime)?\.html$/,"/"+device+"-runtime.html");
    try{localStorage.setItem("pk_online_view_mode",data.targetMode);}catch(e){}
    frame.src=targetRuntime+next.search+next.hash;
  });
})();