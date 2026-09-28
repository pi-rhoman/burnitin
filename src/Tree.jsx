import { useState, useEffect, useRef, useReducer, useContext} from "react";
import { invoke } from "@tauri-apps/api/core";
import * as d3 from "d3";
import Node from "./Node"
import { CurrentTopicContext } from "./App";
import "./Tree.css"
function Tree({
  data,
  radius=400,
}) {
	const { currentTopic, setCurrentTopic } = useContext(CurrentTopicContext)
	var [nodes, setNodes] = useState(null);
	var [zoom, setZoom] = useState(400);
	
	let svg = useRef("svg");
	let [dragging, setDragging] = useState(false);
	let [svgTransformX, setSvgTransformX] = useState(0);
	let [svgTransformY, setSvgTransformY] = useState(0);
	// make the svg zoomable
	function onWheel( e) {
		if (e.target.className.baseVal !== "unzoomable"){
			setZoom(zoom+ e.deltaY)
		}
	}
	// make the svg draggable
	function onMouseDown (e) {
		if (e.button===0){
			if (e.target === svg.current) {
				setCurrentTopic(null);
			}
			setDragging(true)}
	}

	function onMouseMove(e) {
		if (!dragging) {return}
		var CTM = svg.current.getScreenCTM()
		setSvgTransformX(svgTransformX + e.movementX/CTM.a);
		setSvgTransformY(svgTransformY + e.movementY/CTM.d);
	}
	function onMouseUp (e) {
		if (e.button===0){setDragging(false)}
	}
	function onMouseLeave (e) {
		setDragging(false);
	}

	// give each line a source and destination
	var lineGen = d3.lineRadial()
		.angle(d => d.x * Math.PI / 180)
		.radius(d => d.y)

	useEffect(() => {
		// give each node coordinates on the svg
		if (data !== null) {
			var nodes_hierarchy = d3.hierarchy(data.root,
				function(d) {
					return d.subtopics;
				}
			);

			var cluster = d3.cluster().size([360, radius]);
			setNodes(cluster(nodes_hierarchy));
		} 
	}, [data, radius])

	useEffect(() => {
		if (currentTopic != null) {
			// get topic.x and topic.y
			let topic = nodes?.descendants().find((value) => {return value.data.id == currentTopic})
			if (topic != null) {
				// topic.x is theta and topic.y is r
				let theta = topic.x * Math.PI / 180
				let r = topic.y
				// convert polar coordinates to cartesian
				// 0 degrees is up so we need to switch the sin and cos from normal polar coords
				let x = r* Math.sin(theta)
				let y = -r* Math.cos(theta)

				setSvgTransformX(-x);
				setSvgTransformY(-y);
			}
		}
	}, [currentTopic, nodes])
	return (
		<div className="Tree" >
			<svg 
			viewBox={(-svgTransformX-zoom) + " " + (-svgTransformY-zoom) + " " + zoom*2 + " " + zoom*2}
			ref={svg}
			onMouseLeave={onMouseLeave} 
			onMouseMove={onMouseMove} 
			onMouseDown={onMouseDown} 
			onMouseUp={onMouseUp}
			onWheel = {onWheel}
			xmlns:xhtml="http://www.w3.org/1999/svg"
			>
				{ 
					nodes?.links().map((link, index) => {
						return <path 
							key={index} 
							stroke={"black"}
							strokeWidth={radius/200}
							d={lineGen([link.target, link.source])}/>
					})
				}
				{ 
					nodes?.descendants().map((topic, index) => {
						if (topic.data.id !== currentTopic) {
							return <Node 
								key={index} 
								topic={topic}  
								/>
						}
					})
				}
				{/* Render the nodes in two separate parts so the infobox shows up on top */}
				{ 
					nodes?.descendants().map((topic, index) => {
						if (topic.data.id === currentTopic) {
							return <Node 
								key={index} 
								topic={topic}  
								/>
						}
					})
				}
				<g>
				</g>
			</svg>
		</div>
	)
}

export default Tree;
