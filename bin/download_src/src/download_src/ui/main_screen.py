from textual import work
from textual.screen import Screen
from textual.widgets import Static, Button, Header, Footer, Input, ProgressBar
from textual.containers import Vertical, Horizontal, Container
from download_src.services.downloader import download_single


class MainScreen(Screen):
    def compose(self):
        yield Header()
        yield Footer()
        with Container():
            with Vertical():
                yield Static('Ultimate Downloader')
                yield Static('Paste Url Here')
                yield Input(placeholder='https://...', id='link')
                yield Static('Progress Bar')
                yield ProgressBar(id="progress", total=100, show_percentage=True)
                with Horizontal():
                    yield Button('Youtube Music', id='music', classes='download')
                    yield Button('Youtube Video', id='video', classes='download')
                with Horizontal():
                    yield Button('Movie')
                    yield Button('Instagram Carousel')
                with Horizontal():
                    yield Button('Youtube Music Playlist Link')
                    yield Button('Youtube Music Playlist File')


    def on_button_pressed(self, event: Button.Pressed) -> None:
        if event.button.has_class('download'):
            url = self.query_one("#link", Input).value
            if url:
                self.start_download(url, event.button.id)
            else:
                self.notify("Wpisz adres URL!", severity="warning")


    def on_mount(self) -> None:
        self.title = 'Ultimate Downloader'

    @work(thread=True)
    def start_download(self, url: str, selected_type) -> None:
        self.notify("Pobieranie rozpoczęte")
        progress_bar = self.query_one("#progress", ProgressBar)
        
        self.app.call_from_thread(progress_bar.update, progress=0)

        def update_progress(percent: float):
            self.app.call_from_thread(progress_bar.update, progress=percent)

        try:
            download_single(url, update_progress, selected_type) 
            self.notify("Pobieranie zakończone!")
        except Exception as e:
            self.notify(f"Błąd: {e}", severity="error")
