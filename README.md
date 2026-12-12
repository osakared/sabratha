# 🧜🏽‍♀️ Sabratha

[![MIT licensed](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![Build Status](https://github.com/osakared/sabratha/workflows/CI/badge.svg)](https://github.com/osakared/sabratha/actions?query=workflow%3ACI+branch%3Amain)
[![Discourse Topics](https://img.shields.io/discourse/topics?server=https%3A%2F%2Fsupport.tripoli.app)](https://support.tripoli.app)

The headless core of Tripoli, used for datalogging/machine control. Responsible for the data model, communication with instruments, and generating reports. Will be usable in embedded systems. The other component, oea is only responsible for the UI/UX.

## Basic (planned) Architecture

Each instrument connection is its own process, with its own arrow-rs db (tentative) to store rows of data, if applicable. The main process handles forwarding requests to the others and spawning or in embedded contexts, the main process handles both message handling and one instrument connection.

Instrument plugins shall be either built-in, lua scripts or webassembly binaries. And in general, Sabratha shall be scriptable via lua.


