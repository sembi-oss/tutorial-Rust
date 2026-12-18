# tutorial-Rust

## Overview
Code that supports the tutorial [Testing Rust applications](https://docs.getxray.app/display/XRAYCLOUD/Testing+Rust+applications) showcasing how to perform validations in [Rust](https://www.rust-lang.org/tools/install) applications and how to integrate with [Xray Test Management](https://www.getxray.app/) on Jira using JUnit XML reports.

The test automation code implements validations using [cargo-nextest](https://nexte.st/).

## Prerequisites
In order to run this tutorial you need to have Rust and cargo-nextest installed.

## Running
Tests can be executed locally with the following command
```
cargo nextest run
```

## Submitting results to Jira

Results can be submitted to Jira so that they can be shared with the team and their impacts be easily analysed.
This can be achieved using [Xray Test Management](https://www.getxray.app/) as shown in further detail in this [tutorial](https://docs.getxray.app/display/XRAYCLOUD/Testing+Rust+applications).

## Contact

Any questions related with this code, please raise issues in this GitHub project. Feel free to contribute and submit PR's.
For Xray specific questions, please contact [Xray's support team](https://jira.getxray.app/servicedesk/customer/portal/2).

## References

- [Rust](https://www.rust-lang.org/)
- [Rust Documentation](https://doc.rust-lang.org/rust-by-example/index.html)
- [How Xray processes JUnit XML reports](https://docs.getxray.app/display/XRAYCLOUD/Taking+advantage+of+JUnit+XML+reports)
- [cargo-nextest](https://nexte.st/)

## LICENSE

[BSD 3-Clause](LICENSE)
