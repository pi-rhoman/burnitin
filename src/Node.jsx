import {useEffect, useState} from "react";
import { listen } from "@tauri-apps/api/event";
import UnselectedNode from "./UnselectedNode";
import InfoBox from "./InfoBox";
function Node ({
	topic,
	selected,
	setCurrentTopic
}) {
	const [modifiedTopic, setModifiedTopic] = useState(topic)
	function getNode() {
		switch (selected) {
			case false:
				return <UnselectedNode topic={modifiedTopic} select={() => setCurrentTopic(modifiedTopic.data.id)}/>
		default:
				return <InfoBox topic={modifiedTopic}/>;
		}

	}

	useEffect(() => {

		const attributeSet = listen("attribute-set", (event) => {
			if(modifiedTopic.data.id == event.payload.id){
				setModifiedTopic({...modifiedTopic, data:event.payload})
			}
		})

		
		return () => {
			attributeSet.then((fn) => fn())
		}
	})

	useEffect(() => {
		// reset the topic when the parent changes such as when a new topic is added
		setModifiedTopic(topic)
	}, [topic])

	return (
		getNode()
	)
}

export default Node;
