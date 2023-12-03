* [Dependencies](#dependencies)
* [Installation](#installation)
* [Usage](#usage)
    - [Generating Index](#generating-index)
    - [Conditions](#conditions)
    - [Background color](#background-color)
    - [Some logistics](#some-logistics)

## Dependencies
Rust and Cargo are required.

## Installation

Follow the instructions on The Book to install Rust and Cargo: https://doc.rust-lang.org/book/ch01-01-installation.html

## Usage

In the project root, run:
```bash
cargo run
#OR to collect logs in a file
cargo run 2>log.txt      
```
Afterwards, navigate to http://localhost:3000/

### Generating Index

![Alt text](images/image.png)

Note: any .zip files encountered will be extracted before proceeding, so excel files contained in a Zip archive will be handled the same way as regular excel files.


### Conditions

![Alt text](images/image1.png)

Underlined above are two separate independent conditions (search for only DATA). Add new field to add nested conditions.

### Background color

![Alt text](images/image2.png)

Title + Data searches will be red as shown above.
Only Data searches will be yellow.

### Some logistics

Under the assumption that multiple people will load the server simultaneously, this program creates directories /tmp/.tmp* (In Windows, it will be in ..\AppData\Local\Temp​\​.tmp*) to contain all the files uploaded for the scraping process. Periodically delete the generated tmp directories either using a script or manually in order to clean up.