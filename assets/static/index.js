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
    var a;

    xhr.onload = () => {
        if (xhr.status == 200) {
            const OVER = xhr.getResponseHeader("OVER");

            if (OVER == "yes") {
                alert("Download ready")
            }
        } else {
            console.log(`Error: ${xhr.status}`);
        }
    };
    xhr.send();
});

function addNewCondition() {
    const originalConditions = document.querySelector(".new_condition");
    const conditions = document.getElementById("conditions");

    const clonedContent = originalConditions.cloneNode(true);
    clonedContent.removeAttribute("hidden");

    conditions.appendChild(clonedContent);
}

function addNewField(button) {
    const originalField = document.querySelector(".new_field");
    const clonedContent = originalField.cloneNode(true);

    const parentDiv = button.parentElement;
    parentDiv.appendChild(clonedContent);
}

function deleteCondition(button) {
    const parentDiv = button.parentElement;
    parentDiv.remove();
}

function download() {
    const countdownDiv = document.querySelector('.countdown');
    countdownDiv.style.display = 'block';

    window.location.href = '/download';

    let count = 5; // Countdown duration in seconds
    const countdown = document.getElementById('countdown');
    const countdownInterval = setInterval(function () {
        countdown.textContent = count;
        count--;

        if (count === 0) {
            clearInterval(countdownInterval); // Stop the countdown
            window.location.href = '/';
        }
    }, 1000);
}