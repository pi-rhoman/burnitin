import { useState, useEffect, useRef, useReducer} from "react";
import { invoke } from "@tauri-apps/api/core";
import * as d3 from "d3";
import Node from "./Node"
function Tree({
  data,
  setSubject,
  currentTopic,
  setCurrentTopic,
  radius=400,
}) {
	var [nodes, setNodes] = useState(null);
	var [zoom, setZoom] = useState(400);
	
	// make the svg draggable
	let svg = useRef("svg");
	let [dragging, setDragging] = useState(false);
	let [svgTransformX, setSvgTransformX] = useState(0);
	let [svgTransformY, setSvgTransformY] = useState(0);
	function onWheel( e) {
		if (e.target.className.baseVal !== "unzoomable"){
			setZoom(zoom+ e.deltaY)
		}
	}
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
		// get the coordinates within the screen
		function getScreenCoords(element) {
			var x = +element.getAttribute(x);
			var y = +element.getAttribute(y);
			var ctm = element.getCTM();
			var xn = ctm.e + x*ctm.a + y*ctm.c;
			var yn = ctm.f + x*ctm.b + y*ctm.d;
			return { x: xn, y: yn };
		}
		var infobox =  document.getElementById("infobox-group");
		if (infobox) {
			var coords = getScreenCoords(infobox);
			var svgCoords = getScreenCoords(svg.current)
			//get the coordinates within the svg
			setSvgTransformX(-coords.x+svgCoords.x);
			setSvgTransformY(-coords.y+svgCoords.y);
		}
	}, [currentTopic])
	return (
		<div id="tree-container" >
			<svg 
			viewBox={(-svgTransformX-zoom) + " " + (-svgTransformY-zoom) + " " + zoom*2 + " " + zoom*2}
			ref={svg}
			onMouseLeave={onMouseLeave} 
			onMouseMove={onMouseMove} 
			onMouseDown={onMouseDown} 
			onMouseUp={onMouseUp}
			onWheel = {onWheel}
			>
			     <g>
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
								setSubject={setSubject}
								setCurrentTopic={setCurrentTopic} 
								selected={topic.data.id === currentTopic}/>
						}
					})
				}
				{ 
					nodes?.descendants().map((topic, index) => {
						if (topic.data.id === currentTopic) {
							return <Node 
								key={index} 
								topic={topic} 
								setSubject={setSubject}
								setCurrentTopic={setCurrentTopic} 
								selected={topic.data.id === currentTopic}/>
						}
					})
				}
			     </g>
			</svg>
		</div>
	)
}

export default Tree;
