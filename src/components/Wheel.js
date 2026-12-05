import * as THREE from 'three';

import { WHEEL_CONFIG } from '../config.js';
import { core } from '../core.js';

const WCAG_AA_NORMAL = 4.5;

export class Wheel {
  constructor(scene, config = {}) {
    if (!scene) {
      throw new Error('Scene is required');
    }

    this.scene = scene;
    this.wheelGroup = new THREE.Group();
    this.ledLights = [];

    this.config = {
      ...WHEEL_CONFIG,
      ...config,
    };

    this._calculateSegmentBoundaries();
    this._buildWheel();
    this._buildLEDs();
    this._buildPointer();
    this.scene.add(this.wheelGroup);
  }

  _calculateSegmentBoundaries() {
    const segmentAngle = (2 * Math.PI) / this.config.segments.length;
    this.segments = this.config.segments.map((segment, index) => ({
      ...segment,
      startRad: index * segmentAngle,
      endRad: (index + 1) * segmentAngle,
    }));
  }

  _buildWheel() {
    // Warn about segment colors whose labels would be hard to read (#28).
    const audited = this.segments.map(({ label, color }) => ({ label, color }));
    for (const warning of JSON.parse(
      core.audit_segment_contrast(JSON.stringify(audited), WCAG_AA_NORMAL),
    )) {
      console.warn(`[Wheel] ${warning.message}`);
    }
    this.segments.forEach((segment) => {
      const segmentMesh = this._createSegment(
        this.config.innerRadius,
        this.config.outerRadius,
        segment.startRad,
        segment.endRad,
        segment.color,
        segment.label,
      );
      this.wheelGroup.add(segmentMesh);
    });
  }

  _createSegment(innerRadius, outerRadius, startAngle, endAngle, color, label) {
    const shape = new THREE.Shape();
    shape.moveTo(0, 0);

    for (let i = 0; i <= 32; i++) {
      const angle = startAngle + (endAngle - startAngle) * (i / 32);
      shape.lineTo(Math.cos(angle) * outerRadius, Math.sin(angle) * outerRadius);
    }
    shape.lineTo(0, 0);
    shape.closePath();

    const geometry = new THREE.ShapeGeometry(shape);
    const material = new THREE.MeshLambertMaterial({
      color: color,
      side: THREE.DoubleSide,
      emissive: new THREE.Color(color).multiplyScalar(0.1),
    });

    const mesh = new THREE.Mesh(geometry, material);
    const edges = new THREE.EdgesGeometry(geometry);
    const line = new THREE.LineSegments(
      edges,
      new THREE.LineBasicMaterial({ color: 0xff6600, linewidth: 5 }),
    );

    const group = new THREE.Group();
    group.add(mesh);
    group.add(line);
    this._addTextLabel(group, label, startAngle, endAngle, innerRadius, outerRadius, color);

    return group;
  }

  _addTextLabel(
    group,
    text,
    startAngle,
    endAngle,
    innerRadius,
    outerRadius,
    segmentColor = 0x000000,
  ) {
    const canvas = document.createElement('canvas');
    const context = canvas.getContext('2d');
    canvas.width = 256;
    canvas.height = 64;

    context.font = 'bold 36px "Playfair Display", "Times New Roman", serif';
    context.textAlign = 'center';
    context.textBaseline = 'middle';
    // Label color follows the segment so light segments get dark text.
    const textColor = core.best_text_color(segmentColor);
    context.strokeStyle = core.to_css_hex(textColor === 0xffffff ? 0x000000 : 0xffffff);
    context.lineWidth = 3;
    context.strokeText(text, canvas.width / 2, canvas.height / 2);
    context.fillStyle = core.to_css_hex(textColor);
    context.fillText(text, canvas.width / 2, canvas.height / 2);

    const texture = new THREE.CanvasTexture(canvas);
    texture.needsUpdate = true;
    const sprite = new THREE.Sprite(
      new THREE.SpriteMaterial({
        map: texture,
        transparent: true,
        alphaTest: 0.1,
      }),
    );

    const midAngle = (startAngle + endAngle) / 2;
    const labelRadius = outerRadius * 0.8;
    sprite.position.set(Math.cos(midAngle) * labelRadius, Math.sin(midAngle) * labelRadius, 0.1);
    sprite.scale.set(1.0, 0.3, 1);
    sprite.rotation.z = midAngle + Math.PI / 2;

    group.add(sprite);
  }

  _buildLEDs() {
    const { ledCount, ledRadius, ledSize, ledColors } = this.config;

    for (let i = 0; i < ledCount; i++) {
      const angle = (i / ledCount) * Math.PI * 2;
      const color = ledColors[i % ledColors.length];

      const geometry = new THREE.SphereGeometry(ledSize, 12, 12);
      const material = new THREE.MeshLambertMaterial({
        color: color,
        emissive: new THREE.Color(color),
        emissiveIntensity: 0.8,
      });

      const led = new THREE.Mesh(geometry, material);
      led.position.set(Math.cos(angle) * ledRadius, Math.sin(angle) * ledRadius, 0.1);

      this.wheelGroup.add(led);
      this.ledLights.push({ mesh: led, phase: i, angle });
    }
  }

  _buildPointer() {
    const { pointerLength, pointerWidth, pointerColor, pointerPosition } = this.config;

    const arrowShape = new THREE.Shape();
    const halfWidth = pointerWidth / 2;
    arrowShape.moveTo(0, 0);
    arrowShape.lineTo(-halfWidth, pointerLength);
    arrowShape.lineTo(halfWidth, pointerLength);
    arrowShape.lineTo(0, 0);

    const arrowGeometry = new THREE.ShapeGeometry(arrowShape);
    const arrowMaterial = new THREE.MeshLambertMaterial({
      color: pointerColor,
      emissive: new THREE.Color(pointerColor).multiplyScalar(0.2),
      side: THREE.DoubleSide,
    });

    const arrow = new THREE.Mesh(arrowGeometry, arrowMaterial);
    arrow.position.set(0, 0, 0.1);

    const pointerGroup = new THREE.Group();
    pointerGroup.add(arrow);
    pointerGroup.position.set(pointerPosition.x, pointerPosition.y, pointerPosition.z);

    this.scene.add(pointerGroup);
    this.pointer = pointerGroup;
  }

  updateRotation(angle) {
    this.wheelGroup.rotation.z = angle;
  }

  updateLEDs(time, { pulse } = {}) {
    const baseIntensity = 0.8;
    const reduceMotion =
      globalThis.window !== undefined &&
      globalThis.matchMedia('(prefers-reduced-motion: reduce)').matches;
    const pulseOn = typeof pulse === 'boolean' ? pulse : !reduceMotion;
    const pulseAmount = pulseOn ? 0.3 : 0;

    this.ledLights.forEach((led, index) => {
      const phase = (index / this.ledLights.length) * Math.PI * 2;
      const pulse = Math.sin(time * 2 + phase) * pulseAmount + baseIntensity;
      led.mesh.material.emissiveIntensity = pulse;
    });
  }

  /** Segment under the pointer; geometry is computed in Rust. */
  getCurrentSegment() {
    const wheelAngle = this.wheelGroup.rotation.z;
    const [index, segmentStart, segmentEnd] = core.current_segment(
      this.segments.length,
      wheelAngle,
    );
    return {
      index,
      label: this.segments[index]?.label ?? 'Unknown',
      wheelAngle,
      pointerAngle: core.pointer_angle(),
      segmentStart,
      segmentEnd,
    };
  }
}
