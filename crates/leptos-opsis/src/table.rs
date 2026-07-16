use leptos::prelude::*;

// ---------------------------------------------------------------------------
// Class constants
// ---------------------------------------------------------------------------

const TABLE_CONTAINER_BASE: &str = "cn-table-container";
const TABLE_BASE: &str = "cn-table";
const TABLE_HEADER_BASE: &str = "cn-table-header";
const TABLE_BODY_BASE: &str = "cn-table-body";
const TABLE_FOOTER_BASE: &str = "cn-table-footer";
const TABLE_ROW_BASE: &str = "cn-table-row";
const TABLE_HEAD_BASE: &str = "cn-table-head [&>[role=checkbox]]:translate-y-[2px]";
const TABLE_CELL_BASE: &str = "cn-table-cell [&>[role=checkbox]]:translate-y-[2px]";
const TABLE_CAPTION_BASE: &str = "cn-table-caption";

// ---------------------------------------------------------------------------
// Components
// ---------------------------------------------------------------------------

/// Responsive table with horizontal scroll container.
#[component]
pub fn Table(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let table_classes = format!("{} {}", TABLE_BASE, class);

    view! {
        <div data-slot="table-container" class=TABLE_CONTAINER_BASE>
            <table data-slot="table" class=table_classes>
                {children()}
            </table>
        </div>
    }
}

/// `<thead>` element.
#[component]
pub fn TableHeader(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let classes = format!("{} {}", TABLE_HEADER_BASE, class);

    view! {
        <thead data-slot="table-header" class=classes>
            {children()}
        </thead>
    }
}

/// `<tbody>` element.
#[component]
pub fn TableBody(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let classes = format!("{} {}", TABLE_BODY_BASE, class);

    view! {
        <tbody data-slot="table-body" class=classes>
            {children()}
        </tbody>
    }
}

/// `<tfoot>` element.
#[component]
pub fn TableFooter(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let classes = format!("{} {}", TABLE_FOOTER_BASE, class);

    view! {
        <tfoot data-slot="table-footer" class=classes>
            {children()}
        </tfoot>
    }
}

/// `<tr>` element with hover highlight and selection state.
#[component]
pub fn TableRow(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let classes = format!("{} {}", TABLE_ROW_BASE, class);

    view! {
        <tr data-slot="table-row" class=classes>
            {children()}
        </tr>
    }
}

/// `<th>` element.
#[component]
pub fn TableHead(
    #[prop(optional, into)] class: String,
    /// ARIA sort direction for this column header (e.g. "ascending", "descending", "none").
    #[prop(optional, into)]
    aria_sort: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let classes = format!("{} {}", TABLE_HEAD_BASE, class);

    view! {
        <th data-slot="table-head" class=classes aria-sort=move || aria_sort.get()>
            {children()}
        </th>
    }
}

/// `<td>` element.
#[component]
pub fn TableCell(
    #[prop(optional)] colspan: Option<u32>,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let classes = format!("{} {}", TABLE_CELL_BASE, class);

    view! {
        <td data-slot="table-cell" colspan=colspan class=classes>
            {children()}
        </td>
    }
}

/// `<caption>` element, rendered below the table.
#[component]
pub fn TableCaption(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let classes = format!("{} {}", TABLE_CAPTION_BASE, class);

    view! {
        <caption data-slot="table-caption" class=classes>
            {children()}
        </caption>
    }
}
