import { useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import "./App.css";

function App() {
  return <>
    <div className="flex flex-col dark:bg-stone-900 dark:text-white">
      <input type="text" placeholder="Enter url"/>
      <button className="btn">Load audio</button>
    </div>
  </>
}

export default App;
