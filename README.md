Video Downloader Proyect

Este comando permite descargar yt-dlp y FFmpeg de una (Solo Windows).
* cmd o powershell: winget install yt-dlp.yt-dlp Gyan.FFmpeg

Para descargar solo FFmpeg es:
cmd o powershell:
* winget install Gyan.FFmpeg

Para descargar video mp4 en la mejor calidad posible (con un archivo .webcam con el audio)
cmd o powershell: 
*yt-dlp -f "bv*+ba/b" --merge-output-format mp4 "URL_DEL_VIDEO"
o tambien cmd o powershell (para compatibilidad "clasica" segun investigué): 
* yt-dlp -f "bv*[ext=mp4]+ba[ext=m4a]/b[ext=mp4]/bv*+ba/b" --merge-output-format mp4 "URL_DEL_VIDEO"

Para descargar solo el mp3 en la mejor calidad
* cmd o powershell: yt-dlp -x --audio-format mp3 "URL_DEL_VIDEO"
