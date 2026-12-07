//! The crate's shared components; two have a mistake each.

twinui::components! {
    component Badge(words) {
        Text(words, style: display, padding_x: 8)
    }

    component Section(heading) {
        Column(gap: 8) {
            Text(heading, style: headline, colour: primary)
            children
        }
    }

    component Fine(title) {
        Text(title, style: caption)
    }
}
