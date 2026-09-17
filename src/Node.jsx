import {useEffect, useState} from "react";
import { listen } from "@tauri-apps/api/event";
import * as d3 from "d3";
import UnselectedNode from "./UnselectedNode";
import InfoBox from "./InfoBox";
function Node ({
	topic,
	selected,
	setCurrentTopic
}) {
	function getNode() {
		switch (selected) {
			case false:
				return <UnselectedNode topic={topic} select={() => setCurrentTopic(topic.data.id)}/>
		default:
				return <InfoBox topic={topic}/>;
		}

	}

	useEffect(() => {

		const attributeSet = listen("attribute-set", (event) => {
			console.log("attribute set")
			if(topic.data.id == event.payload.id){
				topic = {...topic, data:event.payload}
			}
		})

		
		return () => {
			attributeSet.then((fn) => fn())
		}
	})

	return (
		getNode()
	)
}

export default Node;
