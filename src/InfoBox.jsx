import { invoke } from "@tauri-apps/api/core";
import { useState, useEffect, useRef} from "react"; 

function InfoBox({
	currentTopic,
	setCurrentTopic,
	setSubject,
	x,
	y
}) {
	
	const [currentForm, setCurrentForm] = useState(null)
	const [width, setWidth] = useState(0);
	const [yPosition, setYPosition] = useState(y);
	let name= useRef();
	let difficulty = useRef();
	let understanding= useRef();
	let infoBoxContainer= useRef();	
	
	useEffect(() => {
		let infoboxRect = infoBoxContainer.current.getBoundingClientRect();
		if (window.innerHeight < y + infoboxRect.height) {
			setYPosition(y-infoboxRect.height);	
		} else {
			setYPosition(y)
		}
	})
	function getForm(){	
		let form;
		if (currentTopic === null) {
			return <div></div>
		}
		switch (currentForm) {
			case null:
				form = <div id="select-option">
					<NameSetter onChange={(e) =>setName(e.target.value)} defaultValue ={currentTopic.data.name} />
					<AttributeSetter onChange={setDifficulty} defaultValue={currentTopic.data.difficulty} label="difficulty"/>
					<AttributeSetter onChange={setUnderstanding} defaultValue={currentTopic.data.understanding} label ="understanding"/>
					<button onClick={addTopic}>Add Subtopic</button>
					<button onClick={remove}>Delete Topic</button>
				</div>
				break;
			case "addTopic":
				form = <form id="add-topic"
					onSubmit={submit}>
					<label>name</label>
					<input type="text" ref={name}/>
					<label>difficulty</label>
					<input type="number" ref={difficulty} value="0"/>
					<label>understanding</label>
					<input type="number" ref={understanding} value="0"/>
					<button type="submit"> Submit </button>
					<button>Cancel</button>
				</form>
				break;
		}
		return form;
	}
	
	async function submit(e) {
		e.preventDefault();
		console.log(await invoke("add_subtopic", {
			name: name.current.value, 
			difficulty: parseInt(difficulty.current.value),
			understanding: parseInt(understanding.current.value),
			id:currentTopic.data.id
		}))
		setCurrentForm(null);
	}
	function addTopic() {
		setCurrentForm("addTopic");

	}

	async function remove() {
		setCurrentForm(null);
		setSubject(await invoke("remove_subtopic", {id: currentTopic.data.id}));
		setCurrentTopic(null);
	}

	async function setDifficulty (newValue) {
		setSubject(await invoke("set_difficulty", {id: currentTopic.data.id, difficulty: newValue }))
	}


	async function setUnderstanding(newValue) {
		setSubject(await invoke("set_understanding", {id: currentTopic.data.id, understanding: newValue }))
	}

	async function setName(newValue) {
		setSubject(await invoke("set_name", {id: currentTopic.data.id, name: newValue }))
	}

	return (
		<div id="infobox-container" ref = {infoBoxContainer}
			style= {{
				position:"absolute",
				left: x,
				top: yPosition,
			}}
		>
			{getForm()}
		</div>
	)
};


function AttributeSetter({
	defaultValue,
	onChange,
	label
}) {
 	function setNewValue(newValue) {
		if (1 > newValue) {
			ref.current.value = 1;
		} else if ( 99 < newValue){
			ref.current.value = 99;
		} else {
			ref.current.value = newValue
		}
		onChange(parseInt(ref.current.value));
 	}
	
	function onWheel(e) {
		let newValue  = parseInt(e.target.value) + Math.floor(e.deltaY/10); 

		setNewValue(newValue);
	}


	const ref = useRef();

	useEffect(() => {
		ref.current.value = defaultValue;
	}, [defaultValue])
	

 	return (
 		<div id="attribute-setter">
			<p>{label}</p>
			<div id="attribute-input" >
				<button onClick={(e) => {
					setNewValue(parseInt(ref.current.value) - 1)
					}
				}>-</button>
				<input
					ref={ref}
					type="number"
					onWheel={onWheel}
					defaultValue={defaultValue}
					onChange={onChange}
					disabled="true"
					min="1"
					max="99"
				/>
				<button onClick={(e) => {
					setNewValue(parseInt(ref.current.value) + 1)
					}
				}>+</button>
			</div>
 		</div>
 	)
 }


function NameSetter({
	defaultValue,
	onChange,
}) {

	const ref = useRef();

	useEffect(() => {
		ref.current.value = defaultValue;
	}, [defaultValue])
	

 	return (
		<input ref={ref}onChange={onChange} defaultValue={defaultValue}/>
 	)
 }
export default InfoBox;
