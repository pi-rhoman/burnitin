import { useState, useEffect, useRef} from "react";
import * as d3 from "d3";
function Tree({
  data,
  onNodeClicked,
  onSvgClick,
  width = 640,
  height = 400,
}) {
	let g = useRef("g");
	let svg = useRef("svg");
	let [dragging, setDragging] = useState(false);
	let [svgTransformX, setSvgTransformX] = useState(0);
	let [svgTransformY, setSvgTransformY] = useState(0);
	let [radius, setRadius] = useState(0)
	function colour_interpolate(value) {
		// interpolate between red and green based on the value
		// value should be between 0 and 1
		var ret = d3.interpolate("rgb(255, 0, 0)", "rgb(0, 255, 0)")(value);
		return ret
	}
	function onMouseDown (e) {
		if (e.button===0){setDragging(true)}
		if (e.target == svg.current){onSvgClick()}
		
	}

	function onMouseMove(e) {
		if (!dragging) {return}
		var CTM = svg.current.getScreenCTM()
		setSvgTransformX(svgTransformX + e.movementX/CTM.a),
		setSvgTransformY(svgTransformY + e.movementY/CTM.d)
	}
	function onMouseUp (e) {
		if (e.button===0){setDragging(false)}
	}
	function onMouseLeave (e) {
		setDragging(false);
	}

	function getRadius (d) {
		return d.data.difficulty + 10
	}
	useEffect(() => {
		if (data !== null) {
			setRadius(svg.current.getBoundingClientRect().width/2);
			var nodes = d3.hierarchy(data.root,
				function(d) {
					return d.subtopics;
				}
			);
			var cluster = d3.cluster().size([360, radius]);

			nodes = cluster(nodes);



			var lineGen = d3.lineRadial()
				.angle(d => d.x * Math.PI / 180)
				.radius(d => d.y)

			d3.select(g.current).selectAll(".link").remove()
			var link = d3.select(g.current).selectAll(".link")
				.data(nodes.links()).enter()
				.append("path")
				.classed('link', true)
				.attr('stroke', "darkgray")
				.attr('stroke-width', radius/100)
				.attr("d", (d) => lineGen([d.target, d.source]));
			
			d3.select(g.current).selectAll(".node").remove()

			
			var node = d3.select(g.current).selectAll(".node")
				.data(nodes.descendants()).enter()
				.append("g")
				.classed("node", true)
				.attr("x", 0)
				.attr("y", (d) => -d.y - getRadius(d))
				.on("click", (e,d) => onNodeClicked(e, d))
				.attr("transform", (d) => "rotate(" + d.x + ", 0, 0) translate(" + 0 + "," + -d.y +") " );

			node.append("circle")
				.attr("cx", 0)
				.attr("cy", 0)
			 	.attr("r", (d) => getRadius(d))
			 	.attr("fill", (d) => colour_interpolate((d.data.understanding/100)))

			node.append("text")
				.attr("font-size", (d) => getRadius(d)) 
				.attr("dy", (d) => -getRadius(d)) 
				.style("text-anchor", "middle")
				.style("-webkit-user-select", "none")
				.attr("x", 0)
				.attr("transform", (d) => "rotate(" + -d.x + ", 0, 0)" )
				.text( (d) => d.data.name)

		}
	}, [data, radius])
	return (
		<svg 
			ref={svg}
			onMouseLeave={onMouseLeave} 
			onMouseMove={onMouseMove} 
			onMouseDown={onMouseDown} 
			onMouseUp={onMouseUp}
			viewBox={(-svgTransformX-radius) + " " + (-svgTransformY-radius) + " " + radius*2 + " " + radius*2}
		>
		     <g ref={g}
		>
		     </g>
		</svg>
	)
}

export default Tree;
