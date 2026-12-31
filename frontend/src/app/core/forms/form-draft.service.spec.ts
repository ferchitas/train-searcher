import { TestBed } from '@angular/core/testing';

import { FormDraftService } from './form-draft.service';

describe('FormDraftService', () => {
  let drafts: FormDraftService;

  beforeEach(() => {
    sessionStorage.clear();
    drafts = TestBed.inject(FormDraftService);
  });

  afterEach(() => vi.restoreAllMocks());

  it('saves registered forms and gives each draft back once', () => {
    drafts.register('search', () => ({ origin: 'madrid' }));

    drafts.saveAll();

    expect(drafts.take('search')).toEqual({ origin: 'madrid' });
    expect(drafts.take('search')).toBeNull();
  });

  it('returns null without a draft', () => {
    expect(drafts.take('search')).toBeNull();
  });

  it('stops saving unregistered forms', () => {
    const unregister = drafts.register('search', () => 1);

    unregister();
    drafts.saveAll();

    expect(drafts.take('search')).toBeNull();
  });

  it('keeps a newer registration when an old one unregisters', () => {
    const unregisterOld = drafts.register('search', () => 'old');
    drafts.register('search', () => 'new');

    unregisterOld();
    drafts.saveAll();

    expect(drafts.take('search')).toBe('new');
  });

  it('ignores storage failures', () => {
    vi.spyOn(Storage.prototype, 'setItem').mockImplementation(() => {
      throw new Error('quota');
    });
    drafts.register('search', () => 1);

    expect(() => drafts.saveAll()).not.toThrow();
  });

  it('treats corrupt drafts as missing', () => {
    sessionStorage.setItem('ts:draft:search', '{not json');

    expect(drafts.take('search')).toBeNull();
    expect(sessionStorage.getItem('ts:draft:search')).toBeNull();
  });
});
