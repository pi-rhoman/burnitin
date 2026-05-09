import { useState, useEffect, useRef } from "react";
import { invoke } from "@tauri-apps/api/core";
import Tree from "./Tree";
import InfoBox from "./InfoBox"
import "./App.css"
function App() {
	const [subject, setSubject] = useState(null);
	const [currentTopic, setCurrentTopic] = useState(null);
	const [infoBoxX, setInfoBoxX] = useState(null);
	const [infoBoxY, setInfoBoxY] = useState(null);
	

	async function save() {
		await invoke("save");
	}
	async function load() {
		setSubject(await invoke("load"));
	}
	
	function displayInfoBox(x, y, topic) {
		setCurrentTopic(topic);
		setInfoBoxX(x);
		setInfoBoxY(y); }

	function toggleInfoBox() { 
		if (currentTopic !== null){
			setCurrentTopic(null);
		}
	}
	return (
<div id="app">
	<div>
		<button onClick={save}>Save</button>
		<button onClick={load}>Load</button>
	</div>
	<Tree 
		data={subject} 
		onNodeClicked={(e, topic) => displayInfoBox(e.clientX, e.clientY, topic)}
		onSvgClick={toggleInfoBox}
		/>
	
	
	<InfoBox 
		currentTopic={currentTopic} 
		setCurrentTopic={setCurrentTopic}
		setSubject={setSubject} 
		x={infoBoxX} 
		y={infoBoxY}
		/>
</div>
	)
}

export default App;
