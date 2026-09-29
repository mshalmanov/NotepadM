fn main() {
    #[cfg(windows)]
    {
        let mut res = winres::WindowsResource::new();
        res.set_icon("assets/NotepadM.ico");
        res.compile().expect("failed to embed NotepadM.ico into the exe resources");
    }
}
