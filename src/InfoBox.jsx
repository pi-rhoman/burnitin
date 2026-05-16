import { useRef, useEffect } from "react"
import { invoke } from "@tauri-apps/api/core";
function InfoBox({
	topic,
	setSubject,
	setCurrentTopic	

}){

	const nameInput = useRef("nameInput")

	useEffect(() => {
		console.log
		nameInput.current.value = topic.data.name
	}, [topic])
		
		
	async function addSubtopic(parentTopicId) {
		let [subject, id] = await invoke("add_subtopic", {id: parentTopicId, difficulty:0, understanding:0, name:"new topic"});
		console.log("hello");
		setCurrentTopic(id);
		setSubject(subject);
	}
	async function deleteTopic() {
		setSubject(await invoke("remove_subtopic", {id:topic.data.id}))
	}
	async function setUnderstanding (e){
		let newUnderstanding = Math.floor(topic.data.understanding - e.deltaY/100);
		if (newUnderstanding < 0 ) {
			newUnderstanding = 0;
		} else if (newUnderstanding > 99) {
			newUnderstanding = 99;
		}
		setSubject(await invoke("set_understanding", {id: topic.data.id, understanding:newUnderstanding}));
	}
	async function setDifficulty(e){
		let newDifficulty= Math.floor(topic.data.difficulty- e.deltaY/100);
		if (newDifficulty< 0 ) {
			newDifficulty= 0;
		} else if (newDifficulty> 99) {
			newDifficulty= 99;
		}
		setSubject(await invoke("set_difficulty", {id: topic.data.id, difficulty:newDifficulty}));
	}
	async function setName(e) {
		setSubject(await invoke("set_name", {id: topic.data.id, name:e.target.value}));
	}
	return (
		<g  
			x={0} 
			y={-topic.y} 
			transform={"rotate(" + topic.x + ", 0, 0) translate(" + 0 + "," + -topic.y +") "}> 

		// background	
			<rect
				x={"-10em"}
				y={"-15em"}
				width={"20em"}
				height={"30em"}
				fill="white"
				stroke="black"
				transform={"rotate(" + -topic.x + ", 0, 0)"} 
			/>
		// input for the name
			<foreignObject
				transform={"rotate(" + -topic.x + ", 0, 0)"} 
				fontSize={"2em"}
				x="-5em" 
				y="-7.5em" 
				width="100%" 
				height="100%"
			>
				<input 
					ref={nameInput}
					style={{fontSize:"2em", 
							width:"5em",
							outline:"none",
							border:"none",
							background:"transparent",
							textAlign:"center"
					}}
					type="text" 
					defaultValue={topic.data.name}
					onChange={setName}/>
			</foreignObject>
		// label for the understanding
			<text
				x={"1em"} 
				dy={"-4.5em"}
				fontSize={"2em"} 
				transform={"rotate(" + -topic.x + ", 0, 0)"} 
				style={{WebkitUserSelect:"none",
					textAnchor:"middle"}}
			>
				understanding </text>
		// text of the understanding number
			<text
				x={"-.5em"} 
				dy={"-1em"}
				fontSize={"5em"} 
				transform={"rotate(" + -topic.x + ", 0, 0)"} 
				style={{WebkitUserSelect:"none",
					textAnchor:"middle"}}
				onWheel={setUnderstanding}
			>
				{topic.data.understanding} </text>
		// text of the difficulty number
			<text
				x={".5em"} 
				fontSize={"5em"} 
				transform={"rotate(" + -topic.x + ", 0, 0)"} 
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
				transform={"rotate(" + -topic.x + ", 0, 0)"} 
				style={{WebkitUserSelect:"none",
					textAnchor:"middle"}}
			>
				difficulty</text>
		// add subtopic button
			<foreignObject
				transform={"rotate(" + -topic.x + ", 0, 0)"} 
				fontSize={"2em"}
				x="-5em" 
				y="2em" 
				width="100%" 
				height="100%"
			>
				<button
					onClick={() =>addSubtopic(topic.data.id)}
					style={{fontSize:"1em", 
								width:"10em",
								outline:"none",
								border:"1px solid black",
								background:"transparent",
								textAlign:"center"
						}}
				>
					Add Subtopic
				</button>
			</foreignObject>
		// cancel button
			<foreignObject
				transform={"rotate(" + -topic.x + ", 0, 0)"} 
				fontSize={"2em"}
				x="-5em" 
				y="4em" 
				width="100%" 
				height="100%"
			>
				<button
					onClick={() => setCurrentTopic(null)}
					style={{fontSize:"1em", 
								width:"10em",
								outline:"none",
								border:"1px solid black",
								background:"transparent",
								textAlign:"center"
						}}
				>
					Cancel	
				</button>
			</foreignObject>
			<foreignObject
				transform={"rotate(" + -topic.x + ", 0, 0)"} 
				fontSize={"2em"}
				x="-5em" 
				y="6em" 
				width="100%" 
				height="100%"
			>
				<button
					onClick={() => deleteTopic()}
					style={{fontSize:"1em", 
								width:"10em",
								outline:"none",
								border:"1px solid black",
								background:"transparent",
								textAlign:"center"
						}}
				>
					Delete	
				</button>
			</foreignObject>
		</g>
	)
}
export default InfoBox;
