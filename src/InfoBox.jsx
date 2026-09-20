import { useRef, useEffect, useContext } from "react"
import { invoke } from "@tauri-apps/api/core";
import { SubjectContext } from "./App";
function InfoBox({
	topic
}){
	const { subject } = useContext(SubjectContext)

	async function addSubtopic() {
		await invoke("add_subtopic", {subjectId: subject.id, id: topic.data.id, difficulty:50, understanding:1, name:"new topic"});
	}
	async function deleteTopic() {
		await invoke("remove_subtopic", {subjectId: subject.id, id:topic.data.id})
	}
	async function setUnderstanding (e){
		let newUnderstanding = topic.data.understanding - e.deltaY/Math.abs(e.deltaY);
		if (newUnderstanding < 1 ) {
			newUnderstanding = 1;
		} else if (newUnderstanding > 99) {
			newUnderstanding = 99;
		}
		await invoke("set_understanding", {subjectId: subject.id, id: topic.data.id, understanding:newUnderstanding});
	}
	async function setDifficulty(e){
		let newDifficulty = topic.data.difficulty - e.deltaY/Math.abs(e.deltaY);
		if (newDifficulty< 1 ) {
			newDifficulty= 1;
		} else if (newDifficulty> 99) {
			newDifficulty= 99;
		}
		await invoke("set_difficulty", {subjectId: subject.id, id: topic.data.id, difficulty:newDifficulty});
	}
	async function setName(e) {
		await invoke("set_name", {subjectId: subject.id, id: topic.data.id, name:e.target.textContent});
	}
	return (
		<g  
			x={0} 
			y={-topic.y} 
			transform={"rotate(" + topic.x + ", 0, 0) translate(" + 0 + "," + -topic.y +") "}
		> 

			<g 
				transform={"rotate(" + -topic.x + ", 0, 0)"}
		>
		// background	
				<rect
					y="-20em"
					x="-10em"
					width="20em"
					height="30em"
					fill="white"
					stroke="black"
					strokeWidth="1px"
				/>
			// input for the name
				<foreignObject
					x="-10em" 
					y="-20em" 
					width="20em"
					height="10em"
				>
					<div
						id="name-container"
					>
						<p
							contentEditable="true"
							placeholder={topic.data.name}
							onInput={setName}
						></p>
					</div>
				</foreignObject>
			// label for the understanding
				<text
					x={"1em"} 
					dy={"-4.5em"}
					fontSize={"2em"} 
					style={{WebkitUserSelect:"none",
						textAnchor:"middle"}}
				>
					understanding </text>
			// text of the understanding number
				<text
					x={"-.5em"} 
					dy={"-1em"}
					fontSize={"5em"} 
					className={"unzoomable"}
					style={{WebkitUserSelect:"none",
						textAnchor:"middle"}}
					onWheel={setUnderstanding}
				>
					{topic.data.understanding} </text>
			// text of the difficulty number
				<text
					x={".5em"} 
					fontSize={"5em"} 
					className={"unzoomable"}
					style={{WebkitUserSelect:"none",
						textAnchor:"middle"}}
					onWheel={setDifficulty}
				>
					{topic.data.difficulty} </text>
			// label for the difficulty
				<text
					x={".5em"} 
					dy={"1em"}
					fontSize={"2em"} 
					style={{WebkitUserSelect:"none",
						textAnchor:"middle"}}
				>
					difficulty</text>
				<foreignObject
					x="-10em" 
					y="3em" 
					width="20em"
					height="10em"
				>
					<div
						id="buttons-container"
					>
						<button
							onClick={addSubtopic}
						> Add Subtopic</button>
						<button
							onClick={deleteTopic}
						>Delete</button>
					</div>
				</foreignObject>
			</g>
		</g>
	)
}
export default InfoBox;
