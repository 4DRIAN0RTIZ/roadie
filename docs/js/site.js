(() => {
  document.querySelectorAll('[data-copy]').forEach((button) => {
    button.addEventListener('click', async () => {
      try {
        await navigator.clipboard.writeText(button.dataset.copy);
        button.textContent = 'copied';
      } catch {
        button.textContent = 'select manually';
      }
      window.setTimeout(() => { button.textContent = 'copy'; }, 1600);
    });
  });

  // Sample board: mirrors the TUI rules (fixed state order, one `working` per repo).
  const rail = document.querySelector('.rail');
  if (rail) {
    const states = [...rail.querySelectorAll('.station')].map((el) => el.dataset.state);
    const cards = [
      { n: 42, title: 'Keyboard filters', repo: 'roadie', state: 'idea' },
      { n: 17, title: 'Release checklist', repo: 'mfp', state: 'planned' },
      { n: 51, title: 'Async card loading', repo: 'roadie', state: 'now' },
      { n: 49, title: 'Cache invalidation', repo: 'roadie', state: 'working' },
      { n: 36, title: 'Repo picker', repo: 'roadie', state: 'done' },
    ];
    let selected = cards[2];
    let pending = null;
    const status = document.querySelector('.rig .status');
    const ran = document.querySelector('.ran');
    const confirmBox = document.querySelector('.confirm');
    const movers = [...document.querySelectorAll('[data-move]')];

    const inState = (state) => cards.filter((card) => card.state === state);
    const key = (card) => `${card.repo}-${card.n}`;

    const render = (moved, refocus) => {
      states.forEach((state) => {
        const station = rail.querySelector(`[data-state="${state}"]`);
        const list = inState(state);
        station.querySelector('.count').textContent = list.length;
        station.querySelector('ul').replaceChildren(...list.map((card) => {
          const item = document.createElement('li');
          if (card === moved) item.className = 'swing';
          const pass = document.createElement('button');
          pass.type = 'button';
          pass.className = 'pass';
          pass.dataset.key = key(card);
          pass.setAttribute('aria-pressed', String(card === selected));
          const part = (tag, text) => Object.assign(document.createElement(tag), { textContent: text });
          pass.append(
            part('span', card.repo),
            part('b', `#${card.n}`),
            part('i', card.title),
            part('small', state === 'working' ? '1 per repo' : state),
          );
          pass.addEventListener('click', () => select(card, true));
          item.append(pass);
          return item;
        }));
      });
      const at = states.indexOf(selected.state);
      movers[0].disabled = at === 0;
      movers[1].disabled = at === states.length - 1;
      const pass = rail.querySelector(`[data-key="${key(selected)}"]`);
      if (refocus) pass.focus({ preventScroll: true });
      if (refocus || moved) pass.scrollIntoView({ block: 'nearest', inline: 'nearest' });
    };

    const closeConfirm = () => { pending = null; confirmBox.hidden = true; };

    const select = (card, refocus) => {
      closeConfirm();
      selected = card;
      status.textContent = `Selected #${card.n} in ${card.state}.`;
      render(null, refocus);
    };

    const commit = (card, to, refocus) => {
      const from = card.state;
      const target = `${card.repo} ${card.n}`;
      const edit = `gh issue edit ${card.n} --remove-label roadmap:${from} --add-label roadmap:${to}`;
      let command = from === 'done'
        ? `gh issue edit ${card.n} --add-label roadmap:${to}`
        : edit;
      if (to === 'done') command = `gh issue close ${card.n}`;
      else if (from === 'done') command = `gh issue reopen ${card.n} && ${command}`;
      card.state = to;
      // Keep the moved pass last in its new station.
      cards.splice(cards.indexOf(card), 1);
      cards.push(card);
      ran.textContent = `$ ${command}`;
      status.textContent = `#${card.n} moved from ${from} to ${to}.`;
      render(card, refocus);
    };

    const move = (step, refocus) => {
      closeConfirm();
      const to = states[states.indexOf(selected.state) + step];
      if (!to) return;
      const busy = to === 'working'
        && inState('working').find((card) => card.repo === selected.repo);
      if (busy) {
        pending = { card: selected, to };
        status.textContent = `${selected.repo} already has #${busy.n} in working. Move #${selected.n} there too?`;
        confirmBox.hidden = false;
        return;
      }
      commit(selected, to, refocus);
    };

    const answer = (yes) => {
      if (!pending) return;
      const { card, to } = pending;
      closeConfirm();
      if (yes) commit(card, to, true);
      else {
        status.textContent = `#${card.n} stays in ${card.state}.`;
        render(null, true);
      }
    };

    movers.forEach((button) => button.addEventListener('click', () => move(Number(button.dataset.move))));
    confirmBox.querySelectorAll('[data-confirm]').forEach((button) => {
      button.addEventListener('click', () => answer(button.dataset.confirm === 'yes'));
    });

    // Keys only act while focus is inside the sample board, so page shortcuts stay untouched.
    document.querySelector('.rig').addEventListener('keydown', (event) => {
      if (event.ctrlKey || event.metaKey || event.altKey) return;
      if (pending && ['y', 'n', 'Escape'].includes(event.key)) {
        event.preventDefault();
        answer(event.key === 'y');
        return;
      }
      if (event.key === 'H' || event.key === 'L') {
        event.preventDefault();
        move(event.key === 'H' ? -1 : 1, true);
        return;
      }
      const at = states.indexOf(selected.state);
      const column = inState(selected.state);
      let next = null;
      if (event.key === 'j' || event.key === 'k') {
        next = column[column.indexOf(selected) + (event.key === 'j' ? 1 : -1)];
      } else if (event.key === 'h' || event.key === 'l') {
        const step = event.key === 'h' ? -1 : 1;
        for (let i = at + step; !next && states[i]; i += step) next = inState(states[i])[0];
      } else return;
      event.preventDefault();
      if (next) select(next, true);
    });

    render();
  }

  const versionField = document.querySelector('#site-version');
  const updatedField = document.querySelector('#footer-updated');
  if (versionField || updatedField) {
    fetch('changelog.json')
      .then((res) => {
        if (!res.ok) throw new Error('changelog.json not found');
        return res.json();
      })
      .then((releases) => {
        const released = releases.find((r) => r.version);
        if (versionField && released) versionField.textContent = released.version;

        // Newest commit of the newest entry (unreleased work counts), else its release date.
        const latest = releases.find((r) => r.commits && r.commits.length) || released;
        const ts = latest?.commits?.[0]?.author?.timestamp || latest?.timestamp;
        if (updatedField && ts) {
          updatedField.textContent = `Last updated: ${new Date(ts * 1000).toISOString().slice(0, 10)}`;
        }
      })
      .catch((error) => console.error('Error loading changelog.json:', error));
  }
})();
