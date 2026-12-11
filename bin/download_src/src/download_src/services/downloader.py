import yt_dlp
from pathlib import Path
from datetime import datetime


DOWNLOAD_DIR = Path.home() / "Pobrane" / "download" / datetime.now().strftime('%Y_%m_%d')
DOWNLOAD_DIR.mkdir(parents=True, exist_ok=True)


def download_single(url: str, progress_callback, selected_type: str) -> None:
    def hook(d):
        if d['status'] == 'downloading':
            # Wyliczamy procentowy postęp
            total = d.get('total_bytes') or d.get('total_bytes_estimate', 0)
            downloaded = d.get('downloaded_bytes', 0)
            
            if total > 0:
                percentage = (downloaded / total) * 100
                # Przekazujemy procent do interfejsu
                progress_callback(percentage)

    ydl_opts = {
        'music': {
            "format": "bestaudio/best",
            "paths": {"home": str(DOWNLOAD_DIR),},
            "outtmpl": "%(title)s.%(ext)s",
            "cookiesfrombrowser": ("brave",),
            "js_runtimes": {"node": {},},
            "remote_components": ["ejs:github",],
            "writethumbnail": True,
            "addmetadata": True,
            "postprocessors": [
                {
                    "key": "FFmpegExtractAudio",
                    "preferredcodec": "m4a",
                    "preferredquality": "0",
                },
                {"key": "FFmpegMetadata",},
                {"key": "EmbedThumbnail",},
            ],
            "progress_hooks": [hook],
            "quiet": False,
            "noprogress": False,
        },
        'video': {
            'format': 'bestvideo+bestaudio/best',
            'merge_output_format': 'mp4',
            'paths': {'home': str(DOWNLOAD_DIR)},
            'outtmpl': '%(title)s.%(ext)s',
            'cookiesfrombrowser': ('brave',),
            'js_runtimes': {'node': {}},
            'remote_components': ['ejs:github'],
            'writethumbnail': True,
            'addmetadata': True,
            'postprocessors': [
                {'key': 'FFmpegMetadata'},
                {'key': 'EmbedThumbnail'},
            ],
            'progress_hooks': [hook],
            'quiet': False,
            'noprogress': False,
        }
    }

    with yt_dlp.YoutubeDL(ydl_opts[selected_type]) as ydl:
        ydl.download([url])
