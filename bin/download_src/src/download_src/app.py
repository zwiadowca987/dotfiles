from textual.app import App
from download_src.ui.main_screen import MainScreen


class TodoApp(App):

    def on_mount(self):
        self.push_screen(MainScreen())


def main():
    TodoApp().run()
