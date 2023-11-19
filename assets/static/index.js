// send new data to server
const form = document.getElementById('scrape_excel');

form.addEventListener('submit', (evt) => {
    evt.preventDefault();
    const formData = new FormData(form);
    const params = new URLSearchParams(formData);

    const url_origin = new URL(window.location.href)
    const baseUrl = `${url_origin.protocol}//${url_origin.hostname}:${url_origin.port}/`

    const url = baseUrl + "scrape_excel?" + params.toString();

    console.log(url);

    const xhr = new XMLHttpRequest();
    xhr.open("POST", url);
    xhr.setRequestHeader("Content-Type", "application/json; charset=UTF-8")

    xhr.onload = () => {
        if (xhr.readyState == 4 && xhr.status == 201) {
            console.log(JSON.parse(xhr.responseText));
        } else {
            console.log(`Error: ${xhr.status}`);
        }
    };
    xhr.send();
});


function addNewCondition() {
    // TODO
}